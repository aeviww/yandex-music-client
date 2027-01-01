use super::*;
use std::collections::VecDeque;
use std::io::{self, Seek, SeekFrom, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use symphonia::core::{
    audio::SampleBuffer,
    codecs::{CodecParameters, Decoder as PacketDecoder, DecoderOptions, CODEC_TYPE_OPUS},
    errors::Error as DecodeError,
    formats::{FormatOptions, FormatReader, SeekMode, SeekTo},
    io::{MediaSource, MediaSourceStream},
    meta::MetadataOptions,
    probe::Hint,
    units::Time,
};
use tokio::{runtime::Handle, task::JoinHandle};

const FIRST: u64 = 256 * 1024;
const CHUNK: u64 = 1024 * 1024;
const MAX_STREAM: u64 = 128 * 1024 * 1024;

#[derive(Clone)]
struct Remote {
    url: String,
    reason: &'static str,
}

impl Remote {
    async fn request(&self, start: u64, count: u64) -> Result<reqwest::Response, String> {
        static HTTP: OnceLock<reqwest::Client> = OnceLock::new();
        let http = HTTP.get_or_init(|| {
            network::builder()
                .user_agent("Yandex-Music-API")
                .connect_timeout(Duration::from_secs(8))
                .read_timeout(Duration::from_secs(12))
                .build()
                .expect("audio client")
        });
        http.get(&self.url)
            .header("X-Yandex-Music-Client", crate::yandex::MUSIC_CLIENT)
            .header("Range", format!("bytes={start}-{}", start + count - 1))
            .send_checked(self.reason)
            .await
    }
}

fn range_info(header: &str, start: u64, count: u64) -> Option<(u64, u64)> {
    let (interval, total) = header.strip_prefix("bytes ")?.split_once('/')?;
    let (from, to) = interval.split_once('-')?;
    let (from, to, total) = (
        from.parse::<u64>().ok()?,
        to.parse::<u64>().ok()?,
        total.parse::<u64>().ok()?,
    );
    if total == 0 || total > MAX_STREAM || from != start || start >= total {
        return None;
    }
    (to == (start + count).min(total) - 1).then(|| (total, to - start + 1))
}

async fn read_range(
    mut response: reqwest::Response,
    start: u64,
    count: u64,
) -> Result<(u64, Arc<[u8]>), String> {
    let (total, expected) = response
        .headers()
        .get(reqwest::header::CONTENT_RANGE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| range_info(value, start, count))
        .filter(|_| response.status() == reqwest::StatusCode::PARTIAL_CONTENT)
        .ok_or("Сервер вернул неверный диапазон аудио")?;
    let mut buffer = Vec::with_capacity(expected as usize);
    while let Some(chunk) = response.chunk().await.map_err(|error| error.to_string())? {
        if buffer.len() + chunk.len() > expected as usize {
            return Err("Размер диапазона аудио не совпадает с заголовком".into());
        }
        buffer.extend_from_slice(&chunk);
    }
    if buffer.len() != expected as usize {
        return Err("Сервер прислал неполный диапазон аудио".into());
    }
    Ok((total, buffer.into()))
}

#[derive(Clone)]
pub(super) struct RangeStream {
    remote: Remote,
    size: u64,
    first: Arc<[u8]>,
}

impl RangeStream {
    async fn chunk(&self, start: u64) -> Result<Arc<[u8]>, String> {
        let response = self.remote.request(start, CHUNK).await?;
        let (size, bytes) = read_range(response, start, CHUNK).await?;
        if size != self.size {
            return Err("Размер аудиопотока изменился".into());
        }
        Ok(bytes)
    }
}

pub(super) enum Input {
    Ranges(RangeStream),
    Body(reqwest::Response),
}

impl Input {
    pub(super) async fn open(url: String, reason: &'static str) -> Result<Self, String> {
        let remote = Remote { url, reason };
        let response = remote.request(0, FIRST).await?;
        match response.status() {
            reqwest::StatusCode::PARTIAL_CONTENT => {
                let (size, first) = read_range(response, 0, FIRST).await?;
                Ok(Self::Ranges(RangeStream {
                    remote,
                    size,
                    first,
                }))
            }
            reqwest::StatusCode::OK => Ok(Self::Body(response)),
            status => Err(format!("Сервер аудио ответил {status}")),
        }
    }

    pub(super) fn reusable(&self) -> Option<Self> {
        match self {
            Self::Ranges(stream) => Some(Self::Ranges(stream.clone())),
            Self::Body(_) => None,
        }
    }
}

struct ReadAhead {
    start: u64,
    task: JoinHandle<Result<Arc<[u8]>, String>>,
}

impl Drop for ReadAhead {
    fn drop(&mut self) {
        self.task.abort();
    }
}

struct Ranges {
    stream: RangeStream,
    recent: VecDeque<(u64, Arc<[u8]>)>,
    next: Option<ReadAhead>,
}

impl Ranges {
    fn at(&mut self, position: u64, rt: &Handle) -> io::Result<(u64, Arc<[u8]>)> {
        let start = if position < FIRST {
            0
        } else {
            FIRST + (position - FIRST) / CHUNK * CHUNK
        };
        let data = if start == 0 {
            self.stream.first.clone()
        } else if let Some((_, data)) = self.recent.iter().find(|(offset, _)| *offset == start) {
            data.clone()
        } else {
            let prefetched = self.next.take().filter(|next| next.start == start);
            let result = prefetched.and_then(|mut next| rt.block_on(&mut next.task).ok()?.ok());
            let data = match result {
                Some(bytes) => bytes,
                None => rt
                    .block_on(self.stream.chunk(start))
                    .map_err(io::Error::other)?,
            };
            self.recent.push_back((start, data.clone()));
            if self.recent.len() > 2 {
                self.recent.pop_front();
            }
            data
        };
        let next = start + data.len() as u64;
        if next < self.stream.size
            && next - position <= FIRST / 2
            && !self.recent.iter().any(|(offset, _)| *offset == next)
            && !self.next.as_ref().is_some_and(|job| job.start == next)
        {
            let stream = self.stream.clone();
            self.next = Some(ReadAhead {
                start: next,
                task: rt.spawn(async move { stream.chunk(next).await }),
            });
        }
        Ok((start, data))
    }
}

struct Sequential {
    response: reqwest::Response,
    file: std::fs::File,
    cached: u64,
    length: Option<u64>,
}

impl Sequential {
    fn read_at(&mut self, rt: &Handle, position: u64, output: &mut [u8]) -> io::Result<usize> {
        while position >= self.cached && self.length != Some(self.cached) {
            let Some(chunk) = rt
                .block_on(self.response.chunk())
                .map_err(io::Error::other)?
            else {
                if self.length.is_some_and(|length| length != self.cached) {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "Аудиопоток оборвался",
                    ));
                }
                self.length = Some(self.cached);
                break;
            };
            if self.cached + chunk.len() as u64 > MAX_STREAM {
                return Err(io::Error::other("Аудиопоток слишком большой"));
            }
            self.file.seek(SeekFrom::Start(self.cached))?;
            self.file.write_all(&chunk)?;
            self.cached += chunk.len() as u64;
        }
        self.file.seek(SeekFrom::Start(position))?;
        self.file.read(output)
    }
}

enum Backing {
    Ranges(Ranges),
    Sequential(Mutex<Sequential>),
}

struct Reader {
    handle: Handle,
    backing: Backing,
    position: u64,
    status: Arc<Status>,
}

impl Reader {
    fn new(input: Input, handle: Handle, status: Arc<Status>) -> io::Result<Self> {
        let backing = match input {
            Input::Ranges(stream) => Backing::Ranges(Ranges {
                stream,
                recent: VecDeque::new(),
                next: None,
            }),
            Input::Body(response) => {
                let length = response.content_length();
                if length.is_some_and(|size| size > MAX_STREAM) {
                    return Err(io::Error::other("Аудиопоток слишком большой"));
                }
                Backing::Sequential(Mutex::new(Sequential {
                    response,
                    length,
                    file: tempfile::tempfile()?,
                    cached: 0,
                }))
            }
        };
        Ok(Self {
            handle,
            backing,
            position: 0,
            status,
        })
    }
}

impl Read for Reader {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        if output.is_empty() || self.byte_len().is_some_and(|size| self.position >= size) {
            return Ok(0);
        }
        let result = match &mut self.backing {
            Backing::Ranges(ranges) => {
                ranges
                    .at(self.position, &self.handle)
                    .map(|(offset, data)| {
                        let rest = &data[(self.position - offset) as usize..];
                        let len = rest.len().min(output.len());
                        output[..len].copy_from_slice(&rest[..len]);
                        len
                    })
            }
            Backing::Sequential(stream) => stream
                .get_mut()
                .map_err(|error| io::Error::other(error.to_string()))?
                .read_at(&self.handle, self.position, output),
        };
        match &result {
            Ok(len) => self.position += *len as u64,
            Err(error) => self.status.fail(error.to_string()),
        }
        result
    }
}

impl Seek for Reader {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let position = match from {
            SeekFrom::Start(offset) => Some(offset),
            SeekFrom::Current(delta) => self.position.checked_add_signed(delta),
            SeekFrom::End(delta) => self
                .byte_len()
                .and_then(|size| size.checked_add_signed(delta)),
        }
        .filter(|&offset| offset <= MAX_STREAM);
        self.position = position.ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "Позиция вне аудиопотока")
        })?;
        Ok(self.position)
    }
}

impl MediaSource for Reader {
    fn is_seekable(&self) -> bool {
        self.byte_len().is_some()
    }
    fn byte_len(&self) -> Option<u64> {
        match &self.backing {
            Backing::Ranges(body) => Some(body.stream.size),
            Backing::Sequential(body) => body.lock().ok()?.length,
        }
    }
}

#[derive(Default)]
pub(crate) struct Status {
    buffering: AtomicBool,
    silent_frames: AtomicU64,
    rate: AtomicU64,
    error: Mutex<Option<String>>,
}

impl Status {
    pub(crate) fn buffering(&self) -> bool {
        self.buffering.load(Relaxed)
    }
    pub(crate) fn silent_ms(&self) -> i64 {
        (self.silent_frames.load(Relaxed) * 1000 / self.rate.load(Relaxed).max(1)) as i64
    }
    fn fail(&self, error: String) {
        if let Ok(mut value) = self.error.lock() {
            *value = Some(error);
        }
    }
    pub(crate) fn take_error(&self) -> Option<String> {
        self.error.lock().ok()?.take()
    }
}

// Decode off the audio callback. Only a small PCM queue and the compressed read
// window are kept in memory. An underrun inserts whole silent frames.
struct Buffered {
    rx: Receiver<Vec<i16>>,
    block: std::vec::IntoIter<i16>,
    silent: u16,
    channels: u16,
    rate: u32,
    duration: Option<Duration>,
    status: Arc<Status>,
}

impl Iterator for Buffered {
    type Item = i16;
    fn next(&mut self) -> Option<i16> {
        if self.silent > 0 {
            self.silent -= 1;
            return Some(0);
        }
        if let Some(sample) = self.block.next() {
            return Some(sample);
        }
        match self.rx.try_recv() {
            Ok(block) => {
                self.status.buffering.store(false, Relaxed);
                self.block = block.into_iter();
                self.block.next()
            }
            Err(TryRecvError::Empty) => {
                self.status.buffering.store(true, Relaxed);
                self.status.silent_frames.fetch_add(1, Relaxed);
                self.silent = self.channels - 1;
                Some(0)
            }
            Err(TryRecvError::Disconnected) => {
                self.status.buffering.store(false, Relaxed);
                None
            }
        }
    }
}

impl Source for Buffered {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        self.channels
    }
    fn sample_rate(&self) -> u32 {
        self.rate
    }
    fn total_duration(&self) -> Option<Duration> {
        self.duration
    }
}

struct Decode {
    format: Box<dyn FormatReader>,
    decoder: Codec,
    id: u32,
    skip: u64,
}

enum Codec {
    Symphonia(Box<dyn PacketDecoder>),
    Opus {
        decoder: opus::MSDecoder,
        pcm: Vec<i16>,
        channels: usize,
        start_frame: u64,
        end_frame: Option<u64>,
        demux_delay: u64,
        granule_offset: u64,
    },
}

const OPUS_RATE: u32 = 48_000;

impl Codec {
    fn open(params: &CodecParameters) -> Result<Self, String> {
        if params.codec != CODEC_TYPE_OPUS {
            return symphonia::default::get_codecs()
                .make(params, &DecoderOptions::default())
                .map(Self::Symphonia)
                .map_err(|error| error.to_string());
        }
        let header = params
            .extra_data
            .as_deref()
            .filter(|header| header.len() >= 19 && header.starts_with(b"OpusHead"))
            .ok_or("Неверный заголовок Opus")?;
        let channels = usize::from(header[9]);
        let (streams, coupled, mapping) = match header[18] {
            0 if channels == 1 => (1, 0, &[0][..]),
            0 if channels == 2 => (1, 1, &[0, 1][..]),
            1 if (1..=8).contains(&channels) && header.len() >= 21 + channels => {
                (header[19], header[20], &header[21..21 + channels])
            }
            _ => return Err("Неподдерживаемая конфигурация каналов Opus".into()),
        };
        let mut decoder = opus::MSDecoder::new(OPUS_RATE, streams, coupled, mapping)
            .map_err(|error| error.to_string())?;
        let gain = i16::from_le_bytes([header[16], header[17]]);
        decoder
            .set_gain(i32::from(gain))
            .map_err(|error| error.to_string())?;
        let start_frame = u64::from(u16::from_le_bytes([header[10], header[11]]));
        let demux_delay = u64::from(params.delay.unwrap_or(0));
        Ok(Self::Opus {
            decoder,
            pcm: vec![0; 5_760 * channels], // Up to 120 ms per Opus packet.
            channels,
            start_frame,
            end_frame: params.n_frames.map(|frames| frames + params.start_ts),
            demux_delay,
            granule_offset: if demux_delay != start_frame {
                demux_delay
            } else {
                0
            },
        })
    }
}

impl Decode {
    fn next(&mut self) -> Result<Option<(Vec<i16>, u16, u32)>, String> {
        loop {
            let packet = match self.format.next_packet() {
                Ok(packet) => packet,
                Err(DecodeError::IoError(error))
                    if error.kind() == io::ErrorKind::UnexpectedEof =>
                {
                    return Ok(None)
                }
                Err(error) => return Err(error.to_string()),
            };
            if packet.track_id() != self.id {
                continue;
            }
            let mut buffer;
            let (samples, channels, rate) = match &mut self.decoder {
                Codec::Symphonia(decoder) => {
                    let decoded = match decoder.decode(&packet) {
                        Ok(decoded) => decoded,
                        Err(DecodeError::DecodeError(_)) => continue,
                        Err(error) => return Err(error.to_string()),
                    };
                    let spec = *decoded.spec();
                    buffer = SampleBuffer::<i16>::new(decoded.frames() as u64, spec);
                    buffer.copy_interleaved_ref(decoded);
                    (buffer.samples(), spec.channels.count(), spec.rate)
                }
                Codec::Opus {
                    decoder,
                    pcm,
                    channels,
                    start_frame,
                    end_frame,
                    demux_delay,
                    granule_offset,
                } => {
                    let frames = decoder
                        .decode(&packet.data, pcm, false)
                        .map_err(|error| error.to_string())?;
                    // Recover the raw Ogg timeline before applying Opus pre-skip.
                    // On single-page audio Symphonia can infer end padding as start delay.
                    let trim_start = u64::from(packet.trim_start());
                    if trim_start != 0 {
                        *granule_offset = *demux_delay;
                    }
                    // The initial packet may already be buffered with a zero
                    // timestamp before the demuxer has calculated its delay.
                    let timestamp = if packet.ts() == 0 && trim_start == 0 {
                        0
                    } else {
                        packet.ts() + granule_offset.saturating_sub(trim_start)
                    };
                    let start = start_frame.saturating_sub(timestamp).min(frames as u64) as usize;
                    let end = end_frame
                        .map_or_else(
                            || frames.saturating_sub(packet.trim_end() as usize),
                            |end| end.saturating_sub(timestamp).min(frames as u64) as usize,
                        )
                        .max(start);
                    (
                        &pcm[start * *channels..end * *channels],
                        *channels,
                        OPUS_RATE,
                    )
                }
            };
            let skip = self.skip.min((samples.len() / channels) as u64);
            self.skip -= skip;
            let samples = &samples[skip as usize * channels..];
            if !samples.is_empty() {
                return Ok(Some((samples.to_vec(), channels as u16, rate)));
            }
        }
    }
}

pub(super) async fn decode(input: Input, offset: Duration) -> Result<(Sound, Arc<Status>), String> {
    let handle = Handle::current();
    decode_source(offset, move |status| {
        Reader::new(input, handle, status).map(|reader| Box::new(reader) as Box<dyn MediaSource>)
    })
    .await
}

pub(super) async fn decode_file(
    file: std::fs::File,
    offset: Duration,
) -> Result<(Sound, Arc<Status>), String> {
    decode_source(offset, |_| Ok(Box::new(file))).await
}

async fn decode_source(
    offset: Duration,
    open_reader: impl FnOnce(Arc<Status>) -> io::Result<Box<dyn MediaSource>> + Send + 'static,
) -> Result<(Sound, Arc<Status>), String> {
    let (ready, result) = tokio::sync::oneshot::channel();
    tokio::task::spawn_blocking(move || {
        let status = Arc::new(Status::default());
        let open = || -> Result<_, String> {
            let reader = open_reader(status.clone()).map_err(|error| error.to_string())?;
            let options = FormatOptions {
                enable_gapless: true,
                ..Default::default()
            };
            let mut format = symphonia::default::get_probe()
                .format(
                    &Hint::new(),
                    MediaSourceStream::new(reader, Default::default()),
                    &options,
                    &MetadataOptions::default(),
                )
                .map_err(|error| error.to_string())?
                .format;
            let track = format.default_track().ok_or("В файле нет аудиодорожки")?;
            let id = track.id;
            let params = &track.codec_params;
            let base = params.time_base;
            let sample_rate = params.sample_rate;
            let mut decoder = Codec::open(params)?;
            let delay = match &decoder {
                Codec::Opus { start_frame, .. } => *start_frame,
                Codec::Symphonia(_) => 0,
            };
            let duration = base.zip(params.n_frames).and_then(|(base, frames)| {
                let time = base.calc_time(frames.saturating_sub(delay));
                Duration::try_from_secs_f64(time.seconds as f64 + time.frac).ok()
            });
            let mut skip = 0;
            if !offset.is_zero() {
                let target = duration.map_or(offset, |duration| {
                    offset.min(duration.saturating_sub(Duration::from_millis(1)))
                });
                let seek_target = if matches!(decoder, Codec::Opus { .. }) {
                    target.saturating_sub(Duration::from_millis(80))
                } else {
                    target
                };
                let seek = format
                    .seek(
                        SeekMode::Accurate,
                        SeekTo::Time {
                            time: Time::from(seek_target.as_secs_f64()),
                            track_id: Some(id),
                        },
                    )
                    .map_err(|error| format!("Перемотка недоступна: {error}"))?;
                if let Codec::Opus { start_frame, .. } = &mut decoder {
                    *start_frame += (target.as_secs_f64() * f64::from(OPUS_RATE)).round() as u64;
                } else if let Some((base, rate)) = base.zip(sample_rate) {
                    let time = base.calc_time(seek.required_ts.saturating_sub(seek.actual_ts));
                    skip = ((time.seconds as f64 + time.frac) * rate as f64).round() as u64;
                }
            }
            let mut decode = Decode {
                format,
                decoder,
                id,
                skip,
            };
            let (block, channels, rate) = decode.next()?.ok_or("В файле нет аудиоданных")?;
            if channels == 0 || rate == 0 {
                return Err("Не удалось определить формат аудио".into());
            }
            status.rate.store(rate.into(), Relaxed);
            let (sender, rx) = mpsc::sync_channel(12);
            let sound: Sound = Box::new(Buffered {
                rx,
                block: block.into_iter(),
                silent: 0,
                channels,
                rate,
                duration,
                status: status.clone(),
            });
            Ok(((sound, status.clone()), sender, decode))
        };
        let initialized = std::panic::catch_unwind(std::panic::AssertUnwindSafe(open))
            .unwrap_or_else(|_| Err("Декодер отклонил аудиопоток".into()));
        let ((sound, active), sender, mut decode) = match initialized {
            Ok(pair) => pair,
            Err(error) => {
                let _ = ready.send(Err(error));
                return;
            }
        };
        if ready.send(Ok((sound, active))).is_err() {
            return;
        }
        loop {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| decode.next())) {
                Ok(Ok(Some((samples, _, _)))) => {
                    if sender.send(samples).is_err() {
                        break;
                    }
                }
                Ok(Ok(None)) => break,
                Ok(Err(error)) => {
                    status.fail(error);
                    break;
                }
                Err(_) => {
                    status.fail("Не удалось декодировать аудиопоток".into());
                    break;
                }
            }
        }
    });
    result.await.map_err(|error| error.to_string())?
}

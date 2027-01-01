mod streaming;
pub(crate) use streaming::Status as StreamStatus;

use super::*;
use crate::network::CheckedRequest;
use std::{
    io::{BufRead, BufReader, Read, Seek},
    process::{Child, Command, Stdio},
    sync::{Mutex, OnceLock},
};
pub type Sound = Box<dyn Source<Item = i16> + Send>;
fn ffmpeg() -> Command {
    let mut cmd = Command::new("ffmpeg");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd.args(["-v", "error", "-nostdin"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped());
    cmd
}
struct Radio {
    child: Child,
    reader: std::io::BufReader<std::process::ChildStdout>,
}
impl Drop for Radio {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Iterator for Radio {
    type Item = i16;
    fn next(&mut self) -> Option<i16> {
        let mut b = [0; 2];
        self.reader.read_exact(&mut b).ok()?;
        Some(i16::from_le_bytes(b))
    }
}
impl Source for Radio {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        44100
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}
async fn radio(api: &Yandex, id: &str) -> Result<Sound, String> {
    let url = api.neuro_stream(id).await?.stream_url;
    network::network_access(url.clone(), "Нейромузыка".into()).await?;
    tokio::task::spawn_blocking(move || {
        let mut child = ffmpeg()
            .args([
                "-protocol_whitelist",
                "https,tls,tcp,crypto",
                "-rw_timeout",
                "10000000",
                "-i",
                &url,
                "-vn",
                "-f",
                "s16le",
                "-ac",
                "2",
                "-ar",
                "44100",
                "pipe:1",
            ])
            .spawn()
            .map_err(|e| format!("FFmpeg: {e}"))?;
        let reader = std::io::BufReader::new(child.stdout.take().unwrap());
        let mut stream = Radio { child, reader };
        if stream.next().is_none() || stream.next().is_none() {
            return Err("Не удалось открыть поток нейромузыки".into());
        }
        Ok(Box::new(stream) as Sound)
    })
    .await
    .map_err(|e| e.to_string())?
}

const CENSOR_LIST: &str =
    "https://raw.githubusercontent.com/Hazzz895/FckCensorData/refs/heads/main/list.json";
#[derive(Default)]
struct CensorCatalog {
    tracks: HashMap<String, String>,
    refreshed: Option<std::time::Instant>,
    attempted: Option<std::time::Instant>,
    error: Option<String>,
}
fn censor_catalog() -> &'static Mutex<CensorCatalog> {
    static CATALOG: OnceLock<Mutex<CensorCatalog>> = OnceLock::new();
    CATALOG.get_or_init(Default::default)
}
fn parse_censor_catalog(v: serde_json::Value) -> Result<HashMap<String, String>, String> {
    let obj = v
        .get("tracks")
        .or_else(|| v.as_object().map(|_| &v))
        .and_then(|v| v.as_object())
        .ok_or("Неизвестный формат FckCensorData")?;
    Ok(obj
        .iter()
        .filter_map(|(k, v)| {
            let k = k.split(':').next()?;
            if !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()) {
                let url = v.as_str()?;
                let parsed = url::Url::parse(url).ok()?;
                if parsed.scheme() == "https" {
                    return Some((k.to_owned(), url.to_owned()));
                }
            }
            None
        })
        .collect())
}
pub fn censor_count() -> Option<usize> {
    let c = censor_catalog().lock().ok()?;
    c.refreshed.map(|_| c.tracks.len())
}
pub fn censor_error() -> Option<String> {
    censor_catalog().lock().ok()?.error.clone()
}
pub fn censor_available(id: &str) -> bool {
    censor_catalog()
        .lock()
        .ok()
        .is_some_and(|c| c.tracks.contains_key(id.split(':').next().unwrap_or(id)))
}
pub async fn censor_refresh(api: &Yandex) -> Result<(), String> {
    refresh_catalog(api, false).await
}

pub async fn refresh_catalog(api: &Yandex, retry: bool) -> Result<(), String> {
    static REFRESH: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _refresh = REFRESH.lock().await;
    {
        let mut c = censor_catalog().lock().map_err(|e| e.to_string())?;
        if c.refreshed
            .is_some_and(|t| t.elapsed() < Duration::from_secs(86400))
        {
            return Ok(());
        }
        if !retry
            && c.attempted
                .is_some_and(|t| t.elapsed() < Duration::from_secs(45))
        {
            return c.error.clone().map_or(Ok(()), Err);
        }
        c.attempted = Some(std::time::Instant::now());
    }
    let result = fetch_catalog(api).await;
    let mut catalog = censor_catalog().lock().map_err(|e| e.to_string())?;
    match result {
        Ok(tracks) => {
            catalog.tracks = tracks;
            catalog.error = None;
            catalog.refreshed = Some(std::time::Instant::now());
            Ok(())
        }
        Err(error) => {
            catalog.error = Some(error.clone());
            Err(error)
        }
    }
}

async fn fetch_catalog(api: &Yandex) -> Result<HashMap<String, String>, String> {
    let mut response = api
        .http
        .get(CENSOR_LIST)
        .timeout(Duration::from_secs(8))
        .send_checked("Каталог FckCensor")
        .await?
        .error_for_status()
        .map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        if bytes.len() + chunk.len() > 8 * 1024 * 1024 {
            return Err("Каталог FckCensor слишком большой".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    parse_censor_catalog(serde_json::from_slice(&bytes).map_err(|e| e.to_string())?)
}
pub(crate) fn replacement_url(id: &str) -> Option<String> {
    censor_catalog()
        .lock()
        .ok()?
        .tracks
        .get(id.split(':').next()?)
        .cloned()
}
pub fn guarded<R: Read + std::io::Seek + Send + Sync + 'static>(input: R) -> Result<Sound, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Decoder::new(input)))
        .map_err(|_| "Декодер отклонил аудиофайл".to_owned())?
        .map(|s| Box::new(s) as Sound)
        .map_err(|e| e.to_string())
}
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct TrackRequest {
    pub id: String,
    pub quality: String,
    pub censor: bool,
}

impl TrackRequest {
    async fn passes(&self, api: &Yandex) -> Vec<&'static str> {
        if self.quality == "smart_preview" {
            return quality_passes(&self.quality);
        }
        let mut passes = Vec::new();
        if self.censor {
            if let Err(error) = censor_refresh(api).await {
                eprintln!("[FckCensor] {error}");
            }
            if censor_available(&self.id) {
                passes.push("replacement");
            }
        }
        passes.extend(quality_passes(&self.quality));
        passes
    }
}

fn quality_passes(requested: &str) -> Vec<&'static str> {
    if requested == "smart_preview" {
        return vec!["smart_preview"];
    }
    let quality = ["lossless", "high", "normal", "low"];
    let start = quality.iter().position(|v| *v == requested).unwrap_or(1);
    let mut passes = quality[start..].to_vec();
    passes.push("mp3");
    passes
}

pub(crate) struct Prepared {
    pass: &'static str,
    input: streaming::Input,
    label: String,
}

impl Prepared {
    pub fn reusable(&self) -> Option<Self> {
        Some(Self {
            pass: self.pass,
            input: self.input.reusable()?,
            label: self.label.clone(),
        })
    }

    async fn open(
        api: &Yandex,
        request: &TrackRequest,
        pass: &'static str,
    ) -> Result<Self, String> {
        let (url, label, reason) = if pass == "replacement" {
            (
                replacement_url(&request.id).ok_or("Версия FckCensor недоступна")?,
                "FckCensorData".into(),
                "Аудио FckCensor",
            )
        } else {
            let stream = if pass == "mp3" {
                api.stream_mp3(&request.id).await?
            } else {
                api.stream(&request.id, pass).await?
            };
            (
                stream.url,
                format!(
                    "{} · {} кбит/с",
                    stream.codec.to_uppercase(),
                    stream.bitrate
                ),
                "Данные Яндекс Музыки",
            )
        };
        let input = streaming::Input::open(url, reason).await?;
        Ok(Self { pass, input, label })
    }

    async fn decode(self, offset: Duration) -> Result<Started, String> {
        let cached = self.reusable();
        let (sound, state) = streaming::decode(self.input, offset).await?;
        Ok(Started {
            sound,
            label: self.label,
            state: Some(state),
            cached,
            seeked: true,
        })
    }
}

pub(crate) struct Prefetch {
    pub request: TrackRequest,
    job: tokio::task::JoinHandle<Result<Prepared, String>>,
}

impl Prefetch {
    pub fn new(api: Arc<Yandex>, request: TrackRequest) -> Self {
        let key = request.clone();
        let job = tokio::spawn(async move {
            for pass in key.passes(&api).await {
                if let Ok(prepared) = Prepared::open(&api, &key, pass).await {
                    return Ok(prepared);
                }
            }
            Err("Не удалось предзагрузить аудио".into())
        });
        Self { request, job }
    }

    async fn get(mut self) -> Option<Prepared> {
        if let Ok(Ok(Ok(prepared))) =
            tokio::time::timeout(Duration::from_millis(450), &mut self.job).await
        {
            return Some(prepared);
        }
        None
    }
}

impl Drop for Prefetch {
    fn drop(&mut self) {
        self.job.abort();
    }
}

pub(crate) struct Started {
    pub sound: Sound,
    pub label: String,
    pub state: Option<Arc<StreamStatus>>,
    pub cached: Option<Prepared>,
    pub seeked: bool,
}

impl Started {
    pub fn local(mut sound: Sound, label: &str, offset: Duration) -> Self {
        let seeked = offset.is_zero() || sound.try_seek(offset).is_ok();
        Self {
            sound,
            label: label.into(),
            state: None,
            cached: None,
            seeked,
        }
    }
}

pub(crate) async fn local_file(path: &str, offset: Duration) -> Result<Started, String> {
    let file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let mut input = BufReader::new(file);
    let header = input.fill_buf().map_err(|error| error.to_string())?;
    // Ogg's segment table precedes the first packet, which identifies Opus
    // independently of whether the file is named .opus or .ogg.
    let ogg_opus = header.starts_with(b"OggS")
        && header
            .get(26)
            .and_then(|segments| header.get(27 + usize::from(*segments)..))
            .is_some_and(|packet| packet.starts_with(b"OpusHead"));
    let label = "Локальный файл";
    if !ogg_opus {
        return guarded(input).map(|sound| Started::local(sound, label, offset));
    }
    input.rewind().map_err(|error| error.to_string())?;
    let (sound, state) = streaming::decode_file(input.into_inner(), offset).await?;
    Ok(Started {
        sound,
        label: label.into(),
        state: Some(state),
        cached: None,
        seeked: true,
    })
}

pub(crate) async fn source(
    api: &Yandex,
    request: TrackRequest,
    cached: Option<Prepared>,
    prefetch: Option<Prefetch>,
    offset: Duration,
) -> Result<Started, String> {
    if let Some(station) = request.id.strip_prefix("neuro:") {
        return radio(api, station)
            .await
            .map(|sound| Started::local(sound, "Нейромузыка", offset));
    }
    let warm = match (cached, prefetch) {
        (Some(cached), _) => Some(cached),
        (_, Some(prefetch)) => prefetch.get().await,
        _ => None,
    };
    let mut error = "Не удалось загрузить трек".to_owned();
    if let Some(prepared) = warm {
        match prepared.decode(offset).await {
            Ok(started) => return Ok(started),
            Err(reason) => error = reason,
        }
    }
    for pass in request.passes(api).await {
        match Prepared::open(api, &request, pass).await {
            Ok(prepared) => match prepared.decode(offset).await {
                Ok(started) => return Ok(started),
                Err(reason) => error = reason,
            },
            Err(reason) => error = reason,
        }
    }
    Err(error)
}

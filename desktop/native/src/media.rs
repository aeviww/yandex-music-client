use super::*;
use crate::network::CheckedRequest;
use std::{
    io::{Cursor, Read},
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
            if !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()) {
                let url = v.as_str()?;
                let parsed = url::Url::parse(url).ok()?;
                if parsed.scheme() == "https" {
                    return Some((k.clone(), url.to_owned()));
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
pub fn censor_available(id: &str) -> bool {
    censor_catalog()
        .lock()
        .ok()
        .is_some_and(|c| c.tracks.contains_key(id.split(':').next().unwrap_or(id)))
}
pub async fn censor_refresh(api: &Yandex) -> Result<(), String> {
    static REFRESH: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _refresh = REFRESH.lock().await;
    {
        let mut c = censor_catalog().lock().map_err(|e| e.to_string())?;
        if c.refreshed
            .is_some_and(|t| t.elapsed() < Duration::from_secs(86400))
        {
            return Ok(());
        }
        if c.attempted
            .is_some_and(|t| t.elapsed() < Duration::from_secs(45))
        {
            return Ok(());
        }
        c.attempted = Some(std::time::Instant::now());
    }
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
    let tracks = parse_censor_catalog(serde_json::from_slice(&bytes).map_err(|e| e.to_string())?)?;
    let mut c = censor_catalog().lock().map_err(|e| e.to_string())?;
    c.tracks = tracks;
    c.refreshed = Some(std::time::Instant::now());
    Ok(())
}
async fn replacement(api: &Yandex, id: &str) -> Option<Vec<u8>> {
    if let Err(e) = censor_refresh(api).await {
        eprintln!("[FckCensor] {e}");
    }
    let url = censor_catalog()
        .lock()
        .ok()?
        .tracks
        .get(id.split(':').next()?)
        .cloned()?;
    let mut r = match api
        .http
        .get(url)
        .send_checked("Аудио FckCensor")
        .await
        .and_then(|r| r.error_for_status().map_err(|e| e.to_string()))
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("[FckCensor] {id}: {e}");
            return None;
        }
    };
    let mut data = Vec::new();
    while let Some(b) = r.chunk().await.ok()? {
        if data.len() + b.len() > 64 * 1024 * 1024 {
            return None;
        }
        data.extend_from_slice(&b);
    }
    Some(data)
}
#[test]
fn censor_catalog_v1_parsing() {
    let v = serde_json::json!({"tracks":{"123":"https://example.com/123","456":"http://example.com/456","789":null,"bad":"https://example.com/"}});
    let parsed = parse_censor_catalog(v).unwrap();
    assert_eq!(parsed.len(), 1);
    assert!(parsed.contains_key("123"));
}
// Keep decoded lossless audio on disk, not in RAM, with exact sample-frame seeking.
struct PcmFile {
    reader: Option<hound::WavReader<std::io::BufReader<std::fs::File>>>,
    path: std::path::PathBuf,
}
impl Drop for PcmFile {
    fn drop(&mut self) {
        self.reader.take();
        let _ = std::fs::remove_file(&self.path);
    }
}
impl Iterator for PcmFile {
    type Item = i16;
    fn next(&mut self) -> Option<i16> {
        self.reader.as_mut()?.samples::<i16>().next()?.ok()
    }
}
impl Source for PcmFile {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        self.reader.as_ref().unwrap().spec().channels
    }
    fn sample_rate(&self) -> u32 {
        self.reader.as_ref().unwrap().spec().sample_rate
    }
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f64(
            self.reader.as_ref()?.duration() as f64 / self.sample_rate() as f64,
        ))
    }
    fn try_seek(&mut self, pos: Duration) -> Result<(), rodio::source::SeekError> {
        let frames = (pos.as_secs_f64() * self.sample_rate() as f64) as u32;
        let reader = self.reader.as_mut().unwrap();
        reader
            .seek(frames.min(reader.duration()))
            .map_err(|e| rodio::source::SeekError::Other(Box::new(e)))
    }
}
fn decode_pcm(bytes: &[u8]) -> Result<Sound, String> {
    let path = std::env::temp_dir().join(format!("mashiro-{:032x}.audio", rand::random::<u128>()));
    let output = path.with_extension("wav");
    let mut f = std::fs::File::create_new(&path).map_err(|e| e.to_string())?;
    use std::io::Write;
    let written = f.write_all(bytes);
    drop(f);
    let result = written.and_then(|_| {
        ffmpeg()
            .args(["-protocol_whitelist", "file", "-i"])
            .arg(&path)
            .args(["-vn", "-c:a", "pcm_s16le", "-f", "wav", "-n"])
            .arg(&output)
            .output()
    });
    let _ = std::fs::remove_file(path);
    let reader = result.map_err(|e| e.to_string()).and_then(|out| {
        if !out.status.success() {
            return Err("Ошибка декодирования аудио".into());
        }
        hound::WavReader::open(&output).map_err(|e| e.to_string())
    });
    match reader {
        Ok(reader) => Ok(Box::new(PcmFile {
            reader: Some(reader),
            path: output,
        })),
        Err(e) => {
            let _ = std::fs::remove_file(output);
            Err(e)
        }
    }
}
fn decode(bytes: Arc<[u8]>) -> Result<Sound, String> {
    if bytes.get(4..8) == Some(b"ftyp") {
        return decode_pcm(&bytes);
    }
    if bytes.starts_with(b"fLaC") {
        if let Ok(source) = decode_pcm(&bytes) {
            return Ok(source);
        }
    }
    let native = guarded(Cursor::new(bytes.clone()));
    match native {
        Ok(mut source) => {
            if source.try_seek(Duration::ZERO).is_ok() {
                return Ok(source);
            }
            // Some decoder backends accept a file but do not implement seek.
            // Reopen if the PCM fallback is unavailable.
            decode_pcm(&bytes).or_else(|_| guarded(Cursor::new(bytes)))
        }
        Err(_) => decode_pcm(&bytes),
    }
}
pub fn guarded<R: Read + std::io::Seek + Send + Sync + 'static>(input: R) -> Result<Sound, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Decoder::new(input)))
        .map_err(|_| "Декодер отклонил аудиофайл".to_owned())?
        .map(|s| Box::new(s) as Sound)
        .map_err(|e| e.to_string())
}
type Entry = ((i64, String, String, bool), Arc<[u8]>, String);
fn cache() -> &'static Mutex<std::collections::VecDeque<Entry>> {
    static STORAGE: OnceLock<Mutex<std::collections::VecDeque<Entry>>> = OnceLock::new();
    STORAGE.get_or_init(Default::default)
}
pub fn clear() {
    if let Ok(mut c) = cache().lock() {
        c.clear()
    }
}
pub async fn source(
    api: &Yandex,
    uid: i64,
    id: &str,
    quality: &str,
    censor: bool,
) -> Result<(Sound, String), String> {
    if let Some(station) = id.strip_prefix("neuro:") {
        return radio(api, station).await.map(|s| (s, "Нейромузыка".into()));
    }
    let key = (uid, id.to_owned(), quality.to_owned(), censor);
    let cached = cache().lock().ok().and_then(|c| {
        c.iter()
            .find(|e| e.0 == key)
            .map(|e| (e.1.clone(), e.2.clone()))
    });
    if let Some((bytes, label)) = cached {
        if let Ok(Ok(s)) = tokio::task::spawn_blocking(move || decode(bytes)).await {
            return Ok((s, label));
        }
    }
    let order = ["lossless", "high", "normal", "low"];
    let start = order.iter().position(|v| *v == quality).unwrap_or(1);
    let mut attempts = Vec::new();
    if censor {
        attempts.push("replacement");
    }
    attempts.extend_from_slice(&order[start..]);
    attempts.push("mp3");
    for pass in attempts {
        let (data, label) = if pass == "replacement" {
            match replacement(api, id).await {
                Some(b) => (b, "FckCensorData".to_owned()),
                None => continue,
            }
        } else {
            let stream = if pass == "mp3" {
                api.stream_mp3(id).await
            } else {
                api.stream(id, pass).await
            };
            let Ok(stream) = stream else { continue };
            let Ok(bytes) = api.download_bytes(&stream.url).await else {
                continue;
            };
            (
                bytes,
                format!(
                    "{} · {} кбит/с",
                    stream.codec.to_uppercase(),
                    stream.bitrate
                ),
            )
        };
        let bytes: Arc<[u8]> = data.into();
        let input = bytes.clone();
        let result = tokio::task::spawn_blocking(move || decode(input))
            .await
            .map_err(|e| e.to_string())?;
        if let Ok(sound) = result {
            {
                if let Ok(mut c) = cache().lock() {
                    c.push_back((key, bytes, label.clone()));
                    while c.len() > 8
                        || c.iter().map(|e| e.1.len()).sum::<usize>() > 64 * 1024 * 1024
                    {
                        c.pop_front();
                    }
                }
            }
            return Ok((sound, label));
        }
    }
    Err("Не удалось загрузить трек".into())
}

#[test]
#[ignore = "requires FFmpeg on PATH"]
fn lossless_mp4_plays_without_rodio_seek_panic() {
    let file = ffmpeg()
        .args([
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=0.3",
            "-c:a",
            "flac",
            "-strict",
            "-2",
            "-movflags",
            "frag_keyframe+empty_moov",
            "-f",
            "mp4",
            "pipe:1",
        ])
        .output()
        .unwrap();
    assert!(file.status.success());
    let mut sound = decode(file.stdout.into()).unwrap();
    assert!(sound.try_seek(Duration::from_millis(100)).is_ok());
    assert_eq!(sound.by_ref().count(), 8820);
    assert!(sound.try_seek(Duration::from_millis(10)).is_ok());
    assert!(sound.take(12000).any(|x| x != 0));
}

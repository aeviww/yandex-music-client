use crate::{
    music::artist,
    network::{self, CheckedRequest},
    urlencode, TrackDto, Yandex,
};
use reqwest::{Client, Url};
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub const DEFAULT_SERVER: &str = "https://share.aevi.lol";
// Public client default shared with the Tauri version. Never send it to a custom host.
const CLIENT_KEY: &str = "msh_5f9c162abf1dbac1f6c083530588f423df600b7b";

#[derive(Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Ask,
    Yandex,
    Mp3,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
    pub mode: Mode,
    pub server: String,
    pub custom_key: bool,
    pub enabled: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::Ask,
            server: default_server(),
            custom_key: false,
            enabled: true,
        }
    }
}
fn default_server() -> String {
    option_env!("VITE_SHARE_SERVER")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(DEFAULT_SERVER)
        .trim()
        .trim_end_matches('/')
        .to_owned()
}

pub fn normalize(value: &str) -> Result<String, String> {
    let mut raw = value.trim().trim_end_matches('/').to_owned();
    if raw.is_empty() {
        return Err("Укажи адрес сервера".into());
    }
    if !raw.contains("://") {
        raw.insert_str(0, "https://");
    }
    let u = Url::parse(&raw).map_err(|_| "Проверь адрес сервера")?;
    let local = matches!(u.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if !(u.scheme() == "https" || (local && u.scheme() == "http"))
        || u.host().is_none()
        || !u.username().is_empty()
        || u.password().is_some()
        || u.query().is_some()
        || u.fragment().is_some()
    {
        return Err("Укажи HTTPS-адрес без логина, параметров и фрагмента".into());
    }
    Ok(u.as_str().trim_end_matches('/').to_owned())
}

fn credential(server: &str) -> Result<keyring::Entry, String> {
    use sha2::{Digest, Sha256};
    keyring::Entry::new(
        "mashiro.share",
        &hex::encode(Sha256::digest(server.as_bytes())),
    )
    .map_err(|_| "Не удалось открыть хранилище ключей".into())
}
impl Settings {
    pub fn configure(&mut self, server: &str, key: &str) -> Result<(), String> {
        let server = normalize(server)?;
        let custom_key = if !key.trim().is_empty() {
            credential(&server)?
                .set_password(key.trim())
                .map_err(|_| "Не удалось сохранить ключ в системе")?;
            true
        } else {
            self.custom_key && self.server == server
        };
        if !custom_key {
            Self::bundled_key(&server)?;
        }
        self.server = server;
        self.custom_key = custom_key;
        Ok(())
    }
    pub fn reset(&mut self) -> Result<(), String> {
        if self.custom_key {
            match credential(&self.server)?.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => {}
                Err(_) => return Err("Не удалось удалить ключ".into()),
            }
        }
        self.server = default_server();
        self.custom_key = false;
        Ok(())
    }
    fn key(&self, server: &str) -> Result<String, String> {
        if self.custom_key {
            return credential(server)?
                .get_password()
                .map_err(|_| "Введи ключ доступа заново".into());
        }
        Self::bundled_key(server)
    }
    fn bundled_key(server: &str) -> Result<String, String> {
        if normalize(&default_server()).as_deref() == Ok(server) {
            if let Some(key) = option_env!("VITE_SHARE_TOKEN").filter(|v| !v.trim().is_empty()) {
                return Ok(key.trim().to_owned());
            }
        }
        if server == DEFAULT_SERVER {
            return Ok(CLIENT_KEY.into());
        }
        Err("Укажи ключ доступа для этого сервера".into())
    }
}
pub fn track_url(t: &TrackDto) -> String {
    let id = urlencode(&t.id);
    match t.album_id.as_deref().filter(|s| !s.is_empty()) {
        Some(album) => format!(
            "https://music.yandex.ru/album/{}/track/{id}",
            urlencode(album)
        ),
        None => format!("https://music.yandex.ru/track/{id}"),
    }
}

pub async fn publish(api: &Yandex, track: &TrackDto, settings: Settings) -> Result<String, String> {
    if !settings.enabled {
        return Err("Публикация MP3 отключена".into());
    }
    let server = normalize(&settings.server)?;
    let base = server.clone();
    let token = tokio::task::spawn_blocking(move || settings.key(&base))
        .await
        .map_err(|_| "Хранилище ключей недоступно")??;
    let stream = api.stream_mp3(&track.id).await?;
    if !stream.codec.eq_ignore_ascii_case("mp3") {
        return Err("Для этого трека нет MP3".into());
    }
    let audio = api.download_bytes(&stream.url).await?;
    let http = network::builder()
        .timeout(Duration::from_secs(180))
        .build()
        .map_err(|e| e.to_string())?;
    upload(&http, &server, &token, track, audio).await
}

async fn upload(
    http: &Client,
    server: &str,
    key: &str,
    t: &TrackDto,
    audio: Vec<u8>,
) -> Result<String, String> {
    if audio.is_empty() {
        return Err("Пустой аудиофайл".into());
    }
    let endpoint = format!("{server}/api/tracks");
    let mut created = http
        .post(&endpoint)
        .bearer_auth(key)
        .json(&serde_json::json!({
        "title":t.title,"artist":artist(t),"album":t.album_title.as_deref().unwrap_or_default(),
        "duration":t.duration_ms.unwrap_or_default().max(0).saturating_add(500)/1000,
        "sourceUrl":track_url(t)
        }))
        .send()
        .await
        .map_err(|_| "Сервер публикации недоступен")?;
    if !created.status().is_success() {
        return Err(format!("Сервер отклонил публикацию · {}", created.status()));
    }
    let mut buffer = Vec::new();
    while let Some(bytes) = created.chunk().await.map_err(|_| "Ошибка чтения ответа")?
    {
        if buffer.len() + bytes.len() > 16384 {
            return Err("Слишком большой ответ сервера".into());
        }
        buffer.extend_from_slice(&bytes);
    }
    let body: serde_json::Value =
        serde_json::from_slice(&buffer).map_err(|_| "Некорректный ответ сервера")?;
    // Legacy self-hosted servers only use the configured bearer key.
    let mut permissions = reqwest::header::HeaderMap::new();
    if let Some(value) = body.get("writeToken") {
        let token = value
            .as_str()
            .filter(|v| {
                v.len() == 43
                    && v.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
            })
            .ok_or("Некорректный ключ публикации")?;
        let mut header =
            reqwest::header::HeaderValue::from_str(token).map_err(|_| "Ошибка ключа публикации")?;
        header.set_sensitive(true);
        permissions.insert("x-track-token", header);
    }
    let id = body["id"]
        .as_str()
        .filter(|id| {
            !id.is_empty()
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        })
        .ok_or("Сервер не вернул корректный ID")?;
    let item = format!("{endpoint}/{id}");
    let uploaded = http
        .put(format!("{item}/audio?codec=mp3"))
        .bearer_auth(key)
        .headers(permissions.clone())
        .header("Content-Type", "audio/mpeg")
        .body(audio)
        .send()
        .await;
    let failure = match uploaded {
        Ok(response) if response.status().is_success() => None,
        Ok(response) => Some(format!("Сервер не принял MP3 · {}", response.status())),
        Err(_) => Some("Не удалось загрузить MP3".into()),
    };
    if let Some(error) = failure {
        let _ = http
            .delete(&item)
            .bearer_auth(key)
            .headers(permissions)
            .send()
            .await;
        return Err(error);
    }
    if let Some(cover) = t.cover_url_large.as_ref().or(t.cover_url.as_ref()) {
        let _ = tokio::time::timeout(
            Duration::from_secs(10),
            upload_cover(http, &item, key, cover, permissions),
        )
        .await;
    }
    Ok(format!("{server}/t/{id}"))
}

async fn upload_cover(
    http: &Client,
    item: &str,
    key: &str,
    url: &str,
    permissions: reqwest::header::HeaderMap,
) -> Option<()> {
    let mut response = http
        .get(url)
        .send_checked("Обложка трека")
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let mut data = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if data.len() + chunk.len() > 5 * 1024 * 1024 {
            return None;
        }
        data.extend_from_slice(&chunk);
    }
    let mime = match image::guess_format(&data).ok()? {
        image::ImageFormat::Png => "image/png",
        image::ImageFormat::Jpeg => "image/jpeg",
        image::ImageFormat::WebP => "image/webp",
        image::ImageFormat::Gif => "image/gif",
        _ => return None,
    };
    http.put(format!("{item}/cover"))
        .bearer_auth(key)
        .headers(permissions)
        .header("Content-Type", mime)
        .body(data)
        .send()
        .await
        .ok()?;
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{
        io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
        net::TcpListener,
    };

    #[test]
    fn defaults_links_and_servers() {
        let prefs: crate::Prefs = serde_json::from_str("{}").unwrap();
        assert!(prefs.share.mode == Mode::Ask);
        assert_eq!(
            normalize(" example.org/path/ ").unwrap(),
            "https://example.org/path"
        );
        for invalid in [
            "http://example.org",
            "https://user@host",
            "https://host?q=0",
            "file:///tmp",
        ] {
            assert!(normalize(invalid).is_err());
        }
        assert!(prefs.share.key("https://unrelated.invalid").is_err());
        assert!(prefs
            .share
            .clone()
            .configure("https://unrelated.invalid", "")
            .is_err());
        let mut track = TrackDto {
            id: "11:22".into(),
            ..Default::default()
        };
        assert_eq!(track_url(&track), "https://music.yandex.ru/track/11%3A22");
        track.album_id = Some("22".into());
        assert_eq!(
            track_url(&track),
            "https://music.yandex.ru/album/22/track/11%3A22"
        );
    }

    async fn round_trip(fail: bool) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let mock = tokio::spawn(async move {
            let mut calls = vec![
                (
                    "POST /api/tracks",
                    "201 Created",
                    r#"{"id":"test-1","writeToken":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#,
                ),
                (
                    "PUT /api/tracks/test-1/audio?codec=mp3",
                    if fail { "500 Error" } else { "200 OK" },
                    "",
                ),
            ];
            if fail {
                calls.push(("DELETE /api/tracks/test-1", "200 OK", ""));
            }
            for (method, status, response) in calls {
                let (socket, _) = listener.accept().await.unwrap();
                let mut input = BufReader::new(socket);
                let mut line = String::new();
                input.read_line(&mut line).await.unwrap();
                assert_eq!(line.trim(), format!("{method} HTTP/1.1"));
                let mut headers = String::new();
                loop {
                    line.clear();
                    assert!(input.read_line(&mut line).await.unwrap() > 0);
                    if line == "\r\n" {
                        break;
                    }
                    headers.push_str(&line.to_lowercase());
                }
                assert!(headers.contains("authorization: bearer test-key"));
                assert_eq!(
                    headers.contains("x-track-token: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
                    !method.starts_with("POST")
                );
                let len = headers
                    .lines()
                    .find_map(|s| s.strip_prefix("content-length: "))
                    .unwrap_or("0")
                    .parse()
                    .unwrap();
                let mut body = vec![0; len];
                input.read_exact(&mut body).await.unwrap();
                if method.starts_with("POST") {
                    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
                    assert_eq!(json["duration"], 2);
                    assert_eq!(json["sourceUrl"], "https://music.yandex.ru/track/7");
                    assert_eq!(json["title"], "Тест");
                } else if method.starts_with("PUT") {
                    assert_eq!(body, b"test-bytes");
                    assert!(headers.contains("content-type: audio/mpeg"));
                }
                input.get_mut().write_all(format!("HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{response}",response.len()).as_bytes()).await.unwrap();
            }
        });
        let client = network::builder()
            .no_proxy()
            .timeout(Duration::from_secs(3))
            .build()
            .unwrap();
        let track = TrackDto {
            id: "7".into(),
            title: "Тест".into(),
            duration_ms: Some(1590),
            ..Default::default()
        };
        let result = upload(&client, &base, "test-key", &track, b"test-bytes".to_vec()).await;
        if fail {
            assert!(result.is_err())
        } else {
            assert_eq!(result.unwrap(), format!("{base}/t/test-1"))
        }
        tokio::time::timeout(Duration::from_secs(3), mock)
            .await
            .unwrap()
            .unwrap();
    }
    #[tokio::test]
    async fn upload_and_cleanup() {
        round_trip(false).await;
        round_trip(true).await;
    }
}

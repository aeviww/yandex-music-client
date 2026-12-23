use super::{RelayState, RelayStatus};
use crate::{state::AppState, yandex::Yandex};
use sha2::{Digest, Sha256};
use std::{io::Write, time::Duration};
use tauri::State;

const MAX_FILE: usize = 64 * 1024 * 1024;

fn endpoint(status: &RelayStatus) -> Result<String, String> {
    if !status.connected || status.media_token.is_empty() {
        return Err("Сервер комнаты не поддерживает временное аудио. Обновите сервер.".into());
    }
    let mut url = url::Url::parse(&status.address).map_err(|e| e.to_string())?;
    let scheme = if url.scheme() == "wss" {
        "https"
    } else {
        "http"
    };
    url.set_scheme(scheme)
        .map_err(|_| "Неверный адрес сервера")?;
    let prefix = url
        .path()
        .trim_end_matches("/ws")
        .trim_end_matches('/')
        .to_string();
    url.set_path(&format!("{prefix}/rooms/{}/media", status.room));
    url.set_query(None);
    Ok(url.to_string())
}
fn http() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(180))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| e.to_string())
}
// CDN links may redirect (including HTTP -> HTTPS). These requests carry no
// room token. Authenticated room requests use the separate, strict client above.
fn audio_http() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(180))
        .user_agent("Yandex-Music-API")
        .redirect(reqwest::redirect::Policy::limited(5))
        .build()
        .map_err(|e| e.to_string())
}
async fn checked_bytes(mut response: reqwest::Response) -> Result<Vec<u8>, String> {
    if !response.status().is_success() {
        return Err(format!(
            "Временное аудио комнаты: HTTP {}",
            response.status()
        ));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        if bytes.len() + chunk.len() > MAX_FILE {
            return Err("Трек превышает лимит 64 МиБ".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.is_empty() {
        return Err("Сервер вернул пустое аудио".into());
    }
    Ok(bytes)
}

#[tauri::command]
pub async fn together_media_upload(
    relay: State<'_, RelayState>,
    state: State<'_, AppState>,
    id: String,
) -> Result<String, String> {
    let status = relay.status();
    if !status.is_host() {
        return Err("Загружать аудио может только хост".into());
    }
    let target = endpoint(&status)?;
    let session = state.session()?;
    let yandex = Yandex::new(&session.token);
    let stream = yandex.stream_mp3(&id).await?;
    let audio = checked_bytes(
        audio_http()?
            .get(&stream.url)
            .send()
            .await
            .map_err(|e| e.to_string())?,
    )
    .await?;
    if relay.status().media_token != status.media_token || !relay.status().is_host() {
        return Err("Комната изменилась".into());
    }
    publish_audio(&http()?, &target, &status.media_token, audio).await
}

async fn publish_audio(
    client: &reqwest::Client,
    target: &str,
    token: &str,
    audio: Vec<u8>,
) -> Result<String, String> {
    let digest = format!("{:x}", Sha256::digest(&audio));
    let existing = client
        .get(format!("{target}/by-hash/{digest}"))
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if existing.status().is_success() {
        return audio_id(existing).await;
    }
    // A missing hash (or an older server without this route) requires upload.
    if existing.status() != reqwest::StatusCode::NOT_FOUND {
        return Err(format!(
            "Не удалось проверить кэш комнаты: HTTP {}",
            existing.status()
        ));
    }
    let response = client
        .post(target)
        .bearer_auth(token)
        .header("content-type", "audio/mpeg")
        .body(audio)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    audio_id(response).await
}

async fn audio_id(response: reqwest::Response) -> Result<String, String> {
    if !response.status().is_success() {
        return Err(format!(
            "Не удалось загрузить аудио комнаты: HTTP {}",
            response.status()
        ));
    }
    let body: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
    body["id"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "Сервер не вернул ID аудио".into())
}

#[tauri::command]
pub async fn together_media_download(
    relay: State<'_, RelayState>,
    id: String,
) -> Result<String, String> {
    if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Неверный ID аудио".into());
    }
    let status = relay.status();
    let target = format!("{}/{}", endpoint(&status)?, id);
    let bytes = checked_bytes(
        http()?
            .get(target)
            .bearer_auth(&status.media_token)
            .send()
            .await
            .map_err(|e| e.to_string())?,
    )
    .await?;
    let file = tokio::task::spawn_blocking(move || -> Result<tempfile::NamedTempFile, String> {
        let mut file = tempfile::Builder::new()
            .suffix(".mp3")
            .tempfile()
            .map_err(|e| e.to_string())?;
        file.write_all(&bytes).map_err(|e| e.to_string())?;
        Ok(file)
    })
    .await
    .map_err(|e| e.to_string())??;
    if relay.status().media_token != status.media_token {
        return Err("Комната изменилась".into());
    }
    Ok(relay.keep_media(file))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Read, net::TcpListener};

    #[tokio::test]
    async fn cache_hit_skips_uploading_audio_bytes() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let audio = b"identical mp3".to_vec();
        let digest = format!("{:x}", Sha256::digest(&audio));
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = Vec::new();
            let mut chunk = [0; 1024];
            while !request.windows(4).any(|b| b == b"\r\n\r\n") {
                let count = socket.read(&mut chunk).unwrap();
                assert_ne!(count, 0);
                request.extend_from_slice(&chunk[..count]);
            }
            let request = String::from_utf8(request).unwrap();
            assert!(request.starts_with(&format!("GET /media/by-hash/{digest} HTTP/1.1")));
            let body = r#"{"id":"existing-file"}"#;
            write!(socket, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
            // Closing the listener ensures an unexpected second request fails.
        });
        let id = publish_audio(
            &http().unwrap(),
            &format!("http://{address}/media"),
            "room-token",
            audio,
        )
        .await
        .unwrap();
        assert_eq!(id, "existing-file");
        server.join().unwrap();
    }

    #[tokio::test]
    async fn cdn_follows_308_but_room_requests_do_not() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            for _ in 0..3 {
                let (mut socket, _) = listener.accept().unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut request = Vec::new();
                let mut chunk = [0; 1024];
                while !request.windows(4).any(|b| b == b"\r\n\r\n") {
                    let count = socket.read(&mut chunk).unwrap();
                    assert_ne!(count, 0);
                    request.extend_from_slice(&chunk[..count]);
                }
                let response = if request.starts_with(b"GET /audio ") {
                    "HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\naudio"
                } else {
                    "HTTP/1.1 308 Permanent Redirect\r\nLocation: /audio\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                };
                socket.write_all(response.as_bytes()).unwrap();
            }
        });
        let url = format!("http://{address}/redirect");
        assert_eq!(
            http()
                .unwrap()
                .get(&url)
                .send()
                .await
                .unwrap()
                .status()
                .as_u16(),
            308
        );
        let bytes = checked_bytes(audio_http().unwrap().get(&url).send().await.unwrap())
            .await
            .unwrap();
        assert_eq!(bytes, b"audio");
        server.join().unwrap();
    }
}

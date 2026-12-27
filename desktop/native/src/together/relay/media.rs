use super::RelayState;
use reqwest::{Client, Response, StatusCode};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{io::Read, path::PathBuf, sync::Arc, time::Duration};
use url::Url;

const MAX_FILE: usize = 64 * 1024 * 1024;
const MAX_REPLY: usize = 4096;

#[derive(PartialEq, Eq)]
struct Access {
    endpoint: Url,
    token: String,
    host: u64,
}

impl Access {
    fn new(relay: &RelayState, upload: bool) -> Result<Self, String> {
        let status = relay.status();
        if !status.connected || status.media_token.is_empty() || (upload && !status.is_host()) {
            return Err("Кеш MP3 недоступен для этой комнаты".into());
        }
        let mut endpoint = Url::parse(&status.address).map_err(|e| e.to_string())?;
        let protocol = match endpoint.scheme() {
            "ws" => "http",
            "wss" => "https",
            _ => return Err("Неверный адрес релея".into()),
        };
        endpoint
            .set_scheme(protocol)
            .map_err(|_| "Неверный адрес релея")?;
        let prefix = endpoint
            .path()
            .strip_suffix("/ws")
            .ok_or("Неверный путь релея")?
            .to_owned();
        endpoint.set_path(&prefix);
        endpoint
            .path_segments_mut()
            .map_err(|_| "Неверный путь релея")?
            .pop_if_empty()
            .extend(["rooms", &status.room, "media"]);
        Ok(Self {
            endpoint,
            token: status.media_token,
            host: status.host,
        })
    }

    fn path(&self, segments: &[&str]) -> Url {
        let mut url = self.endpoint.clone();
        url.path_segments_mut()
            .expect("HTTP base URL")
            .extend(segments);
        url
    }

    fn verify(&self, relay: &RelayState, upload: bool) -> Result<(), String> {
        if Self::new(relay, upload).is_ok_and(|access| *self == access) {
            Ok(())
        } else {
            Err("Комната изменилась".into())
        }
    }
}

fn http() -> Result<Client, String> {
    Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(180))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| error.to_string())
}

async fn bounded_bytes(mut response: Response, limit: usize) -> Result<Vec<u8>, String> {
    if !response.status().is_success() {
        return Err(format!("Кеш MP3: HTTP {}", response.status()));
    }
    if response
        .content_length()
        .is_some_and(|size| size > limit as u64)
    {
        return Err("Ответ релея превышает допустимый размер".into());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|error| error.to_string())? {
        if chunk.len() > limit - bytes.len() {
            return Err("Ответ релея превышает допустимый размер".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.is_empty() {
        return Err("Релей вернул пустой ответ".into());
    }
    Ok(bytes)
}

pub(in crate::together) fn valid_id(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[derive(Deserialize)]
struct CacheEntry {
    id: String,
}

async fn entry(response: Response) -> Result<String, String> {
    let bytes = bounded_bytes(response, MAX_REPLY).await?;
    let CacheEntry { id } = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if !valid_id(&id) {
        return Err("Релей вернул неверный идентификатор MP3".into());
    }
    Ok(id)
}

pub(in crate::together) async fn upload(
    relay: &RelayState,
    path: PathBuf,
) -> Result<String, String> {
    let access = Access::new(relay, true)?;
    let (audio, digest) = tokio::task::spawn_blocking(move || {
        if !path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("mp3"))
        {
            return Err("Файл должен иметь расширение MP3".to_owned());
        }
        let file = std::fs::File::open(&path).map_err(|e| e.to_string())?;
        if !file.metadata().map_err(|e| e.to_string())?.is_file() {
            return Err("MP3 должен быть обычным файлом".into());
        }
        let mut bytes = Vec::new();
        file.take(MAX_FILE as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() > MAX_FILE {
            return Err("MP3 превышает лимит 64 МиБ".into());
        }
        let digest = format!("{:x}", Sha256::digest(&bytes));
        let bytes = checked_mp3(bytes)?;
        Ok((bytes, digest))
    })
    .await
    .map_err(|e| e.to_string())??;

    access.verify(relay, true)?;
    let client = http()?;
    let existing = client
        .get(access.path(&["by-hash", &digest]))
        .bearer_auth(&access.token)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let id = if existing.status() == StatusCode::NOT_FOUND {
        access.verify(relay, true)?;
        let response = client
            .post(access.endpoint.clone())
            .bearer_auth(&access.token)
            .header(reqwest::header::CONTENT_TYPE, "audio/mpeg")
            .body(audio.to_vec())
            .send()
            .await
            .map_err(|e| e.to_string())?;
        entry(response).await?
    } else {
        entry(existing).await?
    };
    access.verify(relay, true)?;
    Ok(id)
}

pub(in crate::together) async fn download(
    relay: &RelayState,
    id: &str,
) -> Result<Arc<[u8]>, String> {
    if !valid_id(id) {
        return Err("Неверный идентификатор MP3".into());
    }
    let access = Access::new(relay, false)?;
    let response = http()?
        .get(access.path(&[id]))
        .bearer_auth(&access.token)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let bytes = bounded_bytes(response, MAX_FILE).await?;
    let bytes = tokio::task::spawn_blocking(move || checked_mp3(bytes))
        .await
        .map_err(|e| e.to_string())??;
    access.verify(relay, false)?;
    Ok(bytes)
}

fn checked_mp3(bytes: Vec<u8>) -> Result<Arc<[u8]>, String> {
    let bytes: Arc<[u8]> = bytes.into();
    let mut decoder = rodio::Decoder::new_mp3(std::io::Cursor::new(bytes.clone()))
        .map_err(|e| format!("Не удалось прочитать MP3: {e}"))?;
    decoder.next().ok_or("MP3 не содержит аудио")?;
    Ok(bytes)
}

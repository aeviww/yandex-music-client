use crate::network::CheckedRequest;
use serde_json::json;
use tauri::State;

use crate::state::AppState;
use crate::yandex::{urlencode, Yandex};

fn share_base(server: &str) -> Result<String, String> {
    let server = server.trim().trim_end_matches('/').to_string();
    if !(server.starts_with("http://") || server.starts_with("https://")) {
        return Err(
            "Адрес сервера публикации должен начинаться с http:// или https://".to_string(),
        );
    }
    Ok(server)
}

async fn response_error(response: reqwest::Response, fallback: &str) -> String {
    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    let hint: String = body.chars().take(180).collect();
    if hint.is_empty() {
        format!("{fallback}: {status}")
    } else {
        format!("{fallback}: {status} · {hint}")
    }
}

fn cover_type(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png"
    } else if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else if bytes.starts_with(b"GIF8") {
        "image/gif"
    } else {
        "image/jpeg"
    }
}

async fn upload_cover(
    http: &reqwest::Client,
    server: &str,
    token: &str,
    share_id: &str,
    cover: &str,
) {
    let cover = cover.trim();
    if cover.is_empty() {
        return;
    }
    let response = match http.get(cover).send_checked("Публикация трека").await {
        Ok(response) if response.status().is_success() => response,
        _ => return,
    };
    let bytes = match response.bytes().await {
        Ok(bytes) if !bytes.is_empty() && bytes.len() <= 5 * 1024 * 1024 => bytes,
        _ => return,
    };
    let _ = http
        .put(format!("{server}/api/tracks/{share_id}/cover"))
        .bearer_auth(token)
        .header("Content-Type", cover_type(&bytes))
        .body(bytes)
        .send_checked("Публикация трека")
        .await;
}

#[tauri::command]
pub async fn share_track(
    state: State<'_, AppState>,
    id: String,
    title: String,
    artist: String,
    album: String,
    cover: String,
    duration: u32,
    source: String,
    server: String,
    token: String,
) -> Result<String, String> {
    crate::network::enabled(false)?;
    let server = share_base(&server)?;
    let token = token.trim().to_string();
    if token.is_empty() {
        return Err("Не указан токен сервера публикации".to_string());
    }

    let session = state.session()?;
    let yandex = Yandex::new(&session.token);
    let stream = yandex.stream_mp3(&id).await?;
    let audio = yandex.download_bytes(&stream.url).await?;

    let http = crate::network::builder()
        .timeout(std::time::Duration::from_secs(180))
        .build()
        .map_err(|e| e.to_string())?;

    let created = http
        .post(format!("{server}/api/tracks"))
        .bearer_auth(&token)
        .json(&json!({
            "title": title,
            "artist": artist,
            "album": album,
            "duration": duration,
            "sourceUrl": source,
        }))
        .send_checked("Публикация трека")
        .await
        .map_err(|e| format!("Не удалось связаться с сервером публикации: {e}"))?;

    if !created.status().is_success() {
        return Err(response_error(created, "Сервер публикации отклонил запрос").await);
    }

    let body: serde_json::Value = created
        .json()
        .await
        .map_err(|e| format!("Некорректный ответ сервера публикации: {e}"))?;
    let share_id = body
        .get("id")
        .and_then(|value| value.as_str())
        .ok_or("Сервер публикации не вернул id")?
        .to_string();
    let share_url = format!("{server}/t/{share_id}");

    let uploaded = http
        .put(format!(
            "{server}/api/tracks/{share_id}/audio?codec={}",
            urlencode(&stream.codec)
        ))
        .bearer_auth(&token)
        .header("Content-Type", "audio/mpeg")
        .body(audio)
        .send_checked("Публикация трека")
        .await
        .map_err(|e| format!("Не удалось загрузить аудио: {e}"))?;

    if !uploaded.status().is_success() {
        let error = response_error(uploaded, "Сервер не принял аудио").await;
        let _ = http
            .delete(format!("{server}/api/tracks/{share_id}"))
            .bearer_auth(&token)
            .send_checked("Публикация трека")
            .await;
        return Err(error);
    }

    upload_cover(&http, &server, &token, &share_id, &cover).await;
    Ok(share_url)
}

use super::*;
use crate::network::CheckedRequest;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use hmac::{Hmac, Mac};
use sha2::Sha256;

fn lyrics_from_text(track_id: &str, text: &str, writers: Vec<String>) -> Result<LyricsDto, String> {
    let lines = parse_lrc(text);
    if lines.is_empty() {
        return Err("Для этого трека текста нет".to_string());
    }
    let synced = lines.iter().any(|line| line.time_ms > 0);
    Ok(LyricsDto {
        track_id: track_id.to_string(),
        synced,
        lines,
        writers,
    })
}

impl Yandex {
    async fn lyrics_meta(&self, track_id: &str, format: &str) -> Result<serde_json::Value, String> {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_secs();

        let mut mac =
            Hmac::<Sha256>::new_from_slice(LYRICS_SECRET.as_bytes()).map_err(|e| e.to_string())?;
        mac.update(format!("{track_id}{ts}").as_bytes());
        let sign = BASE64.encode(mac.finalize().into_bytes());

        let url = format!(
            "{BASE}/tracks/{track_id}/lyrics?format={format}&timeStamp={ts}&sign={}",
            urlencode(&sign)
        );
        let resp = self
            .http
            .get(url)
            .timeout(std::time::Duration::from_secs(10))
            .header("Authorization", self.auth())
            .header("X-Yandex-Music-Client", MUSIC_CLIENT)
            .header("Accept", "application/json")
            .header("Accept-Language", "ru")
            .send_checked("Данные Яндекс Музыки")
            .await
            .map_err(|e| e.to_string())?;
        let status = resp.status();
        let body: serde_json::Value = resp.json().await.unwrap_or(serde_json::Value::Null);
        if status.as_u16() == 403 {
            return Err("Текст песни доступен только с подпиской Плюс".to_string());
        }
        if status.as_u16() == 404 {
            return Err("Для этого трека текста нет".to_string());
        }
        if !status.is_success() {
            return Err(format!("Текст недоступен: {}", status.as_u16()));
        }
        Ok(body
            .get("result")
            .cloned()
            .unwrap_or(serde_json::Value::Null))
    }

    async fn lyrics_from_meta(
        &self,
        track_id: &str,
        result: serde_json::Value,
    ) -> Result<LyricsDto, String> {
        let inline = result
            .get("lyrics")
            .and_then(|l| {
                l.get("fullLyrics")
                    .or_else(|| l.get("lyrics"))
                    .or_else(|| l.get("text"))
            })
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let raw = match result.get("downloadUrl").and_then(|v| v.as_str()) {
            Some(download_url) => {
                crate::network::bounded_text(
                    self.http
                        .get(download_url)
                        .timeout(std::time::Duration::from_secs(15))
                        .send_checked("Данные Яндекс Музыки")
                        .await?,
                    2 * 1024 * 1024,
                )
                .await?
            }
            None => inline.ok_or_else(|| "Для этого трека текста нет".to_string())?,
        };

        let writers = result
            .get("writers")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|w| w.as_str().map(|s| s.to_string()))
                    .collect::<Vec<String>>()
            })
            .unwrap_or_default();

        lyrics_from_text(track_id, &raw, writers)
    }

    async fn lyrics_supplement(&self, track_id: &str) -> Result<(String, Vec<String>), String> {
        let url = format!("{BASE}/tracks/{track_id}/supplement");
        let resp = self
            .http
            .get(url)
            .timeout(std::time::Duration::from_secs(7))
            .header("Authorization", self.auth())
            .header("X-Yandex-Music-Client", MUSIC_CLIENT)
            .header("Accept", "application/json")
            .header("Accept-Language", "ru")
            .send_checked("Данные Яндекс Музыки")
            .await
            .map_err(|e| e.to_string())?;
        if !resp.status().is_success() {
            return Err(format!("Текст недоступен: {}", resp.status().as_u16()));
        }
        let body: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        let node = body
            .get("result")
            .and_then(|r| r.get("lyrics"))
            .cloned()
            .unwrap_or(serde_json::Value::Null);
        let text = node
            .get("fullLyrics")
            .or_else(|| node.get("lyrics"))
            .or_else(|| node.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if text.trim().is_empty() {
            return Err("Для этого трека текста нет".to_string());
        }
        let writers = node
            .get("textAuthor")
            .and_then(|v| v.as_str())
            .map(|s| {
                s.split(',')
                    .map(|p| p.trim().to_string())
                    .filter(|p| !p.is_empty())
                    .collect::<Vec<String>>()
            })
            .unwrap_or_default();
        Ok((text, writers))
    }

    pub async fn lyrics(&self, track_id: &str) -> Result<LyricsDto, String> {
        let id = track_id.split(':').next().unwrap_or(track_id);

        let error = match self.lyrics_meta(id, "LRC").await {
            Ok(result) => match self.lyrics_from_meta(id, result).await {
                Ok(lyrics) => return Ok(lyrics),
                Err(err) => err,
            },
            Err(err) => err,
        };

        if let Ok(result) = self.lyrics_meta(id, "TEXT").await {
            if let Ok(lyrics) = self.lyrics_from_meta(id, result).await {
                return Ok(lyrics);
            }
        }

        if let Ok((text, writers)) = self.lyrics_supplement(id).await {
            if let Ok(lyrics) = lyrics_from_text(id, &text, writers) {
                return Ok(lyrics);
            }
        }

        Err(error)
    }
}

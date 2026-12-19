use crate::network::CheckedRequest;
use serde_json::Value;
use std::sync::OnceLock;
use std::time::Duration;

const UA: &str = "mashiro/1.0 (Yandex Music desktop client)";

fn http() -> Result<&'static reqwest::Client, String> {
    static CLIENT: OnceLock<Option<reqwest::Client>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            crate::network::builder()
                .timeout(Duration::from_secs(12))
                .user_agent(UA)
                .build()
                .ok()
        })
        .as_ref()
        .ok_or_else(|| "не удалось создать http-клиент".to_string())
}

pub(super) fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len() * 3);
    for byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char)
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

pub(super) async fn get_json(url: &str, provider: &str) -> Result<Option<Value>, String> {
    let response = http()?
        .get(url)
        .header("Accept", "application/json")
        .send_checked("Тексты и сведения об исполнителях")
        .await
        .map_err(|e| format!("{provider} недоступен: {e}"))?;
    let status = response.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !status.is_success() {
        return Err(format!("{provider} ответил {}", status.as_u16()));
    }
    response
        .json()
        .await
        .map(Some)
        .map_err(|e| format!("{provider}: непонятный ответ ({e})"))
}

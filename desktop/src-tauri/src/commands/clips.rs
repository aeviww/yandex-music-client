use crate::network::CheckedRequest;
use serde_json::Value;

fn restricted(data: &Value) -> bool {
    data.as_object().is_some_and(|fields| fields.iter().any(|(name, value)| {
        let key = name.to_ascii_lowercase();
        ["drm", "widevine", "playready", "fairplay", "encrypted", "licenseurl"].iter()
            .any(|flag| key.contains(flag)) && !value.is_null() && value.as_bool() != Some(false)
    }))
}

fn select_stream(data: &Value) -> Option<Value> {
    let content = &data["content"];
    if restricted(data) || restricted(content) || data.get("error").is_some_and(|e| !e.is_null()) {
        return None;
    }
    let streams = content["streams"].as_array()?;
    for format in ["HLS", "MP4"] {
        for item in streams {
            if restricted(item) || !item["stream_type"].as_str().is_some_and(|s| s.eq_ignore_ascii_case(format)) {
                continue;
            }
            let Some(url) = item["url"].as_str().and_then(|s| reqwest::Url::parse(s).ok()) else { continue };
            if url.scheme() == "https" && url.username().is_empty() && url.password().is_none()
                && url.port().is_none() && url.host_str().is_some_and(|host|
                    host.ends_with(".yandex.ru") || host.ends_with(".yandex.net") || host.ends_with(".yandexcdn.net"))
            {
                return Some(serde_json::json!({"url":item["url"],"format":format}));
            }
        }
    }
    None
}

pub(super) async fn stream(id: &str) -> Result<Value, String> {
    if id.is_empty() || id.len() > 128 || !id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')) {
        return Err("Неверный идентификатор видео".into());
    }
    let client = crate::network::builder().timeout(std::time::Duration::from_secs(15))
        .build().map_err(|e| e.to_string())?;
    let data = client.get(format!("https://frontend.vh.yandex.ru/player/{id}.json"))
        .query(&[("service", "ya-music"), ("from", "ya-music"), ("hidden", "*")])
        .send_checked("Видеоклип Яндекс Музыки").await.map_err(|e| e.to_string())?
        .error_for_status().map_err(|e| e.to_string())?
        .json::<Value>().await.map_err(|e| e.to_string())?;
    select_stream(&data).ok_or_else(|| "Нет доступного видео".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_clear_yandex_streams_are_playable() {
        let mut data = json!({"content":{"streams":[
            {"stream_type":"HLS","url":"https://strm.yandex.ru.example.org/file"},
            {"stream_type":"MP4","url":"https://strm.yandex.ru/file.mp4"}
        ]}});
        assert_eq!(select_stream(&data).unwrap()["format"], "MP4");
        data["content"]["streams"][1]["drm"] = json!(true);
        assert!(select_stream(&data).is_none());
    }
}

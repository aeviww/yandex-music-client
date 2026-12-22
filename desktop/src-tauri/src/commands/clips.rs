use crate::network::CheckedRequest;
use serde_json::Value;

fn unpack_page(body: &Value) -> Result<(&[Value], usize), String> {
    let page = body.get("result").unwrap_or(body);
    let rows = page
        .get("items")
        .unwrap_or(page)
        .as_array()
        .ok_or("Нет списка клипов")?;
    let total = page["pager"]["total"]
        .as_u64()
        .map(|n| n as usize)
        .unwrap_or(rows.len());
    Ok((rows, total))
}

pub(super) async fn artist_clips(
    client: &crate::yandex::Yandex,
    id: &str,
) -> Result<Value, String> {
    let mut clips = Vec::new();
    for index in 0..10 {
        let path = format!("/artists/{id}/blocks/artist-clips?page={index}&page-size=50");
        let body = match client.get_document(&path).await {
            Ok(body) => body,
            Err(_) if !clips.is_empty() => break,
            Err(error) => return Err(error),
        };
        let (rows, total) = unpack_page(&body)?;
        clips.extend_from_slice(rows);
        if rows.is_empty() || clips.len() >= total {
            break;
        }
    }
    Ok(Value::Array(clips))
}

fn restricted(data: &Value) -> bool {
    data.as_object().is_some_and(|fields| {
        fields.iter().any(|(name, value)| {
            let key = name.to_ascii_lowercase();
            [
                "drm",
                "widevine",
                "playready",
                "fairplay",
                "encrypted",
                "licenseurl",
            ]
            .iter()
            .any(|flag| key.contains(flag))
                && !value.is_null()
                && value.as_bool() != Some(false)
        })
    })
}

fn select_stream(data: &Value) -> Option<Value> {
    let content = &data["content"];
    if restricted(data)
        || restricted(content)
        || data
            .get("error")
            .is_some_and(|e| !e.is_null() && e != "" && e != false)
    {
        return None;
    }
    let streams = content["streams"].as_array()?;
    for format in ["HLS", "MP4"] {
        for item in streams {
            if restricted(item)
                || !item["stream_type"]
                    .as_str()
                    .is_some_and(|s| s.eq_ignore_ascii_case(format))
            {
                continue;
            }
            let Some(url) = item["url"]
                .as_str()
                .and_then(|s| reqwest::Url::parse(s).ok())
            else {
                continue;
            };
            if url.scheme() == "https"
                && url.username().is_empty()
                && url.password().is_none()
                && url.port().is_none()
                && url.host_str().is_some_and(|host| {
                    host.ends_with(".yandex.ru")
                        || host.ends_with(".yandex.net")
                        || host.ends_with(".yandexcdn.net")
                })
            {
                return Some(serde_json::json!({"url":item["url"],"format":format}));
            }
        }
    }
    None
}

pub(super) async fn stream(id: &str) -> Result<Value, String> {
    if id.is_empty()
        || id.len() > 128
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err("Неверный идентификатор видео".into());
    }
    let client = crate::network::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;
    let data = client
        .get(format!("https://frontend.vh.yandex.ru/player/{id}.json"))
        .query(&[
            ("service", "ya-music"),
            ("from", "ya-music"),
            ("hidden", "*"),
        ])
        .send_checked("Видеоклип Яндекс Музыки")
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json::<Value>()
        .await
        .map_err(|e| e.to_string())?;
    select_stream(&data).ok_or_else(|| "Нет доступного видео".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn artist_pages_work_with_and_without_result() {
        let page = json!({"items":[{"data":{"clip":{"id":637132}}}],"pager":{"total":55}});
        for body in [page.clone(), json!({"result":page})] {
            let (rows, total) = unpack_page(&body).unwrap();
            assert_eq!(total, 55);
            assert_eq!(rows[0]["data"]["clip"]["id"], 637132);
        }
    }

    #[test]
    fn only_clear_yandex_streams_are_playable() {
        let mut data = json!({"error":"","content":{"streams":[
            {"stream_type":"HLS","url":"https://strm.yandex.ru.example.org/file"},
            {"stream_type":"MP4","url":"https://strm.yandex.ru/file.mp4"}
        ]}});
        assert_eq!(select_stream(&data).unwrap()["format"], "MP4");
        data["content"]["streams"][1]["drm"] = json!(true);
        assert!(select_stream(&data).is_none());
    }
}

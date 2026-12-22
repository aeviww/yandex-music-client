use crate::network::CheckedRequest;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;
use std::time::Duration;

#[derive(Serialize)]
pub struct LineMatch {
    pub title: String,
    pub artist: String,
    duration_ms: Option<u64>,
    pub fragment: String,
    pub source: &'static str,
}

fn fragment(text: &str, query: &str) -> Option<String> {
    // Match whole words across punctuation and line breaks. Only return the matching excerpt.
    let clean = parse::strip_tags(text);
    let words: Vec<_> = clean
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let wanted: Vec<_> = query.split_whitespace().collect();
    if wanted.is_empty() || words.len() < wanted.len() {
        return None;
    }
    let normalized: Vec<_> = words.iter().map(|w| norm(w)).collect();
    let start = normalized
        .windows(wanted.len())
        .position(|slice| slice == wanted.as_slice())?;
    let end = start + wanted.len();
    let left = start.saturating_sub(3);
    let right = (end + 3).min(words.len());
    Some(format!(
        "{}{}{}",
        if left > 0 { "… " } else { "" },
        words[left..right].join(" "),
        if right < words.len() { " …" } else { "" }
    ))
}

fn genius(body: &Value, query: &str) -> Vec<LineMatch> {
    body["sections"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|section| section["hits"].as_array().into_iter().flatten())
        .filter_map(|hit| {
            let song = &hit["result"];
            let excerpt = hit["highlights"]
                .as_array()?
                .iter()
                .filter(|item| item["property"] == "lyrics")
                .find_map(|item| fragment(item["value"].as_str()?, query))?;
            Some(LineMatch {
                title: parse::text(song, "title")?,
                artist: parse::text(song, "artist_names")
                    .or_else(|| parse::text(&song["primary_artist"], "name"))?,
                duration_ms: None,
                fragment: excerpt,
                source: "Genius",
            })
        })
        .collect()
}

fn netease(body: &Value, query: &str) -> Vec<LineMatch> {
    body["result"]["songs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|song| {
            Some(LineMatch {
                title: parse::text(song, "name")?,
                artist: parse::text(&song["artists"][0], "name")?,
                duration_ms: song["duration"].as_u64(),
                fragment: fragment(song["lyrics"]["txt"].as_str()?, query)?,
                source: "NetEase",
            })
        })
        .collect()
}

async fn fetch_netease(query: &str) -> Result<Value, String> {
    let value = http::http()?
        .get("https://music.163.com/api/search/get")
        .query(&[("s", query), ("type", "1006"), ("limit", "20")])
        .timeout(Duration::from_secs(8))
        .send_checked("Поиск текста песни")
        .await
        .map_err(|_| "NetEase недоступен")?
        .error_for_status()
        .map_err(|_| "Ошибка NetEase")?
        .json::<Value>()
        .await
        .map_err(|_| "Ошибка ответа NetEase")?;
    if value["code"] != 200 || !value["result"].is_object() {
        return Err("Не удалось получить результаты NetEase".into());
    }
    Ok(value)
}

pub async fn search_lyric_line(
    query: String,
    providers: Vec<String>,
) -> Result<Vec<LineMatch>, String> {
    let normalized = norm(&query);
    if normalized.split_whitespace().count() < 2 || query.chars().count() > 160 {
        return Err("Введи от двух слов до 160 символов".into());
    }
    let path = format!(
        "/search/lyrics?per_page=10&q={}",
        http::encode(query.trim())
    );
    let use_genius = providers.iter().any(|s| s == "genius");
    let use_netease = providers.iter().any(|s| s == "netease");
    if !use_genius && !use_netease {
        return Ok(Vec::new());
    }
    let (a, b) = tokio::join!(
        async {
            if use_genius {
                http::get_site(&path).await
            } else {
                Err(String::new())
            }
        },
        async {
            if use_netease {
                fetch_netease(query.trim()).await
            } else {
                Err(String::new())
            }
        }
    );
    let a = a.ok().filter(|v| v["sections"].is_array());
    if a.is_none() && b.is_err() {
        return Err("Сервисы поиска по тексту недоступны".into());
    }
    let mut songs = a.map(|body| genius(&body, &normalized)).unwrap_or_default();
    if let Ok(body) = b {
        songs.extend(netease(&body, &normalized));
        // A shorter query can retrieve a different set of candidate songs.
        // Still require every word of the original line in the returned lyrics.
        if songs.is_empty() {
            let words: Vec<_> = normalized.split_whitespace().collect();
            let alternate = if words.len() >= 4 {
                words[..(words.len() - 1).min(5)].join(" ")
            } else {
                normalized.clone()
            };
            if alternate != query.trim() {
                if let Ok(Ok(extra)) =
                    tokio::time::timeout(Duration::from_secs(4), fetch_netease(&alternate)).await
                {
                    songs.extend(netease(&extra, &normalized));
                }
            }
        }
    }
    let mut seen = HashSet::new();
    songs.retain(|song| {
        !song.artist.is_empty() && seen.insert((norm(&song.title), norm(&song.artist)))
    });
    songs.truncate(8);
    Ok(songs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[tokio::test]
    #[ignore = "requires live lyrics services"]
    async fn live_line_search() {
        let hits = search_lyric_line(
            "выхожу один я на дорогу".into(),
            vec!["genius".into(), "netease".into()],
        )
        .await
        .unwrap();
        assert!(!hits.is_empty());
        assert!(hits
            .iter()
            .all(|hit| norm(&hit.fragment).contains("выхожу один я на дорогу")));
    }

    #[test]
    fn checks_words_across_lines_ignoring_markup_and_case() {
        assert_eq!(
            fragment("Ветер, <b>Ёж</b>\nи дождь", "еж и дождь").as_deref(),
            Some("Ветер Ёж и дождь")
        );
        assert!(fragment("небо и звёзды", "небо и звездышки").is_none());
        assert!(fragment("", "").is_none());
    }

    #[test]
    fn reads_only_matching_lyrics_from_both_sources() {
        let g = json!({"sections":[{"hits":[{"result":{"id":1,"title":"Sky","artist_names":"A"},
            "highlights":[{"property":"title","value":"red sky"},{"property":"lyrics","value":"blue sky"}]}]}]});
        assert!(genius(&g, "red sky").is_empty());
        assert_eq!(genius(&g, "blue sky")[0].artist, "A");
        let n = json!({"result":{"songs":[{"name":"Sky","artists":[{"name":"B"}],"duration":42000,
            "lyrics":{"txt":"blue sky"}},{"name":"Blue sky"}]}});
        assert_eq!(netease(&n, "blue sky")[0].duration_ms, Some(42000));
        assert!(netease(&n, "red sky").is_empty());
    }
}
pub fn norm(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut gap = false;

    for ch in value.to_lowercase().chars() {
        let ch = if ch == 'ё' { 'е' } else { ch };
        if ch.is_alphanumeric() {
            if gap && !out.is_empty() {
                out.push(' ');
            }
            gap = false;
            out.push(ch);
        } else {
            gap = true;
        }
    }

    out
}
mod parse {
    use serde_json::Value;
    pub fn strip_tags(html: &str) -> String {
        let normalized = html
            .replace("<br/>", "\n")
            .replace("<br />", "\n")
            .replace("<br>", "\n")
            .replace("</p>", "\n")
            .replace("</div>", "\n")
            .replace("</li>", "\n");

        let mut out = String::with_capacity(normalized.len());
        let mut inside = false;
        for ch in normalized.chars() {
            match ch {
                '<' => inside = true,
                '>' => inside = false,
                other if !inside => out.push(other),
                _ => {}
            }
        }
        out.replace("&amp;", "&").replace("&#39;", "’")
    }
    pub fn text(v: &Value, k: &str) -> Option<String> {
        Some(v[k].as_str()?.trim().to_string())
    }
}
mod http {
    use crate::network::CheckedRequest;

    use std::sync::OnceLock;
    use std::time::Duration;

    use serde_json::Value;

    pub const SITE: &str = "https://genius.com/api";
    pub const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";

    pub fn http() -> Result<&'static reqwest::Client, String> {
        static CLIENT: OnceLock<Option<reqwest::Client>> = OnceLock::new();
        CLIENT
            .get_or_init(|| {
                crate::network::builder()
                    .timeout(Duration::from_secs(15))
                    .user_agent(UA)
                    .build()
                    .ok()
            })
            .as_ref()
            .ok_or_else(|| "не удалось создать http-клиент".to_string())
    }

    pub fn encode(value: &str) -> String {
        let mut out = String::with_capacity(value.len() * 3);
        for byte in value.as_bytes() {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    out.push(*byte as char)
                }
                b' ' => out.push('+'),
                other => out.push_str(&format!("%{other:02X}")),
            }
        }
        out
    }

    fn unwrap_response(body: Value) -> Value {
        body.get("response").cloned().unwrap_or(body)
    }

    fn status_error(status: u16) -> Option<String> {
        match status {
            401 | 403 => Some("Genius не принял токен".to_string()),
            404 => Some("Genius: ничего не найдено".to_string()),
            429 => Some("Genius просит подождать: слишком много запросов".to_string()),
            code if !(200..300).contains(&code) => Some(format!("Genius ответил {code}")),
            _ => None,
        }
    }

    pub async fn get_site(path: &str) -> Result<Value, String> {
        let resp = http()?
            .get(format!("{SITE}{path}"))
            .header("Accept", "application/json")
            .header("X-Requested-With", "XMLHttpRequest")
            .send_checked("Поиск текста песни")
            .await
            .map_err(|e| format!("Genius недоступен: {e}"))?;

        let status = resp.status().as_u16();
        if let Some(error) = status_error(status) {
            return Err(error);
        }

        let body: Value = resp
            .json()
            .await
            .map_err(|e| format!("Genius прислал не JSON: {e}"))?;

        Ok(unwrap_response(body))
    }
}

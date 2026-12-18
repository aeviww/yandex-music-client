use super::norm;
use crate::lyrics::{
    http::{encode, get_json},
    lrc::{parse_lrc, plain_lines},
    model::{LrcLine, LrcLyrics},
};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

const API: &str = "https://lrclib.net/api";
const SEARCH_LIMIT: usize = 12;

fn cache() -> &'static Mutex<HashMap<String, Option<LrcLyrics>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<LrcLyrics>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn text(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn build(item: &Value) -> Option<LrcLyrics> {
    let title = text(item.get("trackName")).unwrap_or_default();
    let artist = text(item.get("artistName")).unwrap_or_default();
    let instrumental = item
        .get("instrumental")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let mut synced = false;
    let mut lines: Vec<LrcLine> = Vec::new();

    if let Some(raw) = text(item.get("syncedLyrics")) {
        let parsed = parse_lrc(&raw);
        if parsed.iter().any(|line| !line.text.is_empty()) {
            synced = true;
            lines = parsed;
        }
    }

    if lines.is_empty() {
        if let Some(raw) = text(item.get("plainLyrics")) {
            lines = plain_lines(&raw);
        }
    }

    if lines.is_empty() {
        if !instrumental {
            return None;
        }
        lines.push(LrcLine {
            time_ms: 0,
            text: "Инструментальная композиция".to_string(),
        });
    }

    Some(LrcLyrics {
        id: item.get("id").and_then(Value::as_i64).unwrap_or(0),
        title,
        artist,
        album: text(item.get("albumName")),
        duration: item.get("duration").and_then(Value::as_f64),
        instrumental,
        synced,
        lines,
        source: "lrclib".to_string(),
    })
}

fn score(item: &LrcLyrics, title: &str, artist: &str, duration: Option<f64>) -> i32 {
    let want_title = norm(title);
    let want_artist = norm(artist);
    let got_title = norm(&item.title);
    let got_artist = norm(&item.artist);

    let mut points = 0;

    if got_title == want_title {
        points += 4;
    } else if got_title.contains(&want_title) || want_title.contains(&got_title) {
        points += 2;
    } else {
        points -= 3;
    }

    if !want_artist.is_empty() {
        if got_artist == want_artist {
            points += 3;
        } else if got_artist.contains(&want_artist) || want_artist.contains(&got_artist) {
            points += 2;
        } else {
            points -= 2;
        }
    }

    if let (Some(want), Some(got)) = (duration, item.duration) {
        let diff = (want - got).abs();
        if diff <= 3.0 {
            points += 3;
        } else if diff <= 8.0 {
            points += 1;
        } else if diff > 25.0 {
            points -= 3;
        }
    }

    if item.synced {
        points += 1;
    }

    points
}

async fn exact(
    title: &str,
    artist: &str,
    album: Option<&str>,
    duration: Option<f64>,
) -> Option<LrcLyrics> {
    let mut url = format!(
        "{API}/get?track_name={}&artist_name={}",
        encode(title),
        encode(artist)
    );
    if let Some(album) = album.filter(|a| !a.trim().is_empty()) {
        url.push_str(&format!("&album_name={}", encode(album)));
    }
    if let Some(duration) = duration {
        url.push_str(&format!("&duration={}", duration.round() as i64));
    }

    match get_json(&url, "LRCLIB").await {
        Ok(Some(payload)) => build(&payload),
        _ => None,
    }
}

async fn search(title: &str, artist: &str) -> Vec<LrcLyrics> {
    let mut url = format!("{API}/search?track_name={}", encode(title));
    if !artist.trim().is_empty() {
        url.push_str(&format!("&artist_name={}", encode(artist)));
    }

    let payload = match get_json(&url, "LRCLIB").await {
        Ok(Some(payload)) => payload,
        _ => return Vec::new(),
    };

    payload
        .as_array()
        .map(|items| {
            items
                .iter()
                .take(SEARCH_LIMIT)
                .filter_map(build)
                .collect::<Vec<LrcLyrics>>()
        })
        .unwrap_or_default()
}

pub(crate) async fn lookup(
    title: String,
    artist: String,
    album: Option<String>,
    duration: Option<f64>,
    force: Option<bool>,
) -> Result<Option<LrcLyrics>, String> {
    let title = title.trim().to_string();
    let artist = artist.trim().to_string();
    if title.is_empty() {
        return Ok(None);
    }

    let key = format!(
        "{}|{}|{}",
        norm(&title),
        norm(&artist),
        duration.map(|d| d.round() as i64).unwrap_or(0)
    );

    if !force.unwrap_or(false) {
        if let Some(hit) = cache().lock().ok().and_then(|c| c.get(&key).cloned()) {
            return Ok(hit);
        }
    }

    let mut found = exact(&title, &artist, album.as_deref(), duration).await;

    if found.is_none() {
        found = exact(&title, &artist, None, None).await;
    }

    if found.is_none() {
        let mut best: Option<(i32, LrcLyrics)> = None;
        for item in search(&title, &artist).await {
            let points = score(&item, &title, &artist, duration);
            if best.as_ref().map(|(top, _)| points > *top).unwrap_or(true) {
                best = Some((points, item));
            }
        }
        found = best
            .filter(|(points, _)| *points >= 3)
            .map(|(_, item)| item);
    }

    if let Ok(mut cache) = cache().lock() {
        cache.insert(key, found.clone());
    }

    Ok(found)
}

pub(crate) fn clear_cache() {
    if let Ok(mut cache) = cache().lock() {
        cache.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn falls_back_to_plain_or_instrumental() {
        let plain =
            build(&json!({"syncedLyrics": "invalid", "plainLyrics": "First\nSecond"})).unwrap();
        assert!(!plain.synced);
        assert_eq!(plain.lines.len(), 2);
        assert_eq!(plain.source, "lrclib");
        assert!(build(&json!({"instrumental":true})).unwrap().instrumental);
        assert!(build(&json!({})).is_none());
    }
}

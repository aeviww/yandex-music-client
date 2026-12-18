use super::norm;
use crate::lyrics::{
    http::{encode, get_json},
    lrc::parse_lrc,
    LrcLyrics,
};
use serde_json::Value;

const API: &str = "https://music.163.com/api";

fn netease_id(data: &Value, title: &str, artist: &str, duration: Option<f64>) -> Option<i64> {
    let title = norm(title);
    let artist = norm(artist);
    data.pointer("/result/songs")?
        .as_array()?
        .iter()
        .find_map(|song| {
            let matches = song["artists"]
                .as_array()?
                .iter()
                .any(|a| a["name"].as_str().is_some_and(|name| norm(name) == artist));
            if !matches || norm(song["name"].as_str()?) != title {
                return None;
            }
            if let Some(seconds) = duration {
                if (song["duration"].as_f64()? / 1000.0 - seconds).abs() > 5.0 {
                    return None;
                }
            }
            song["id"].as_i64()
        })
}

pub(crate) async fn lookup(
    title: &str,
    artist: &str,
    duration: Option<f64>,
) -> Result<Option<LrcLyrics>, String> {
    let query = encode(&format!("{artist} {title}"));
    let search = format!("{API}/search/get?s={query}&type=1&limit=10&offset=0");
    let Some(data) = get_json(&search, "NetEase").await? else {
        return Ok(None);
    };
    let Some(id) = netease_id(&data, title, artist, duration) else {
        return Ok(None);
    };
    let url = format!("{API}/song/lyric?id={id}&lv=1");
    let Some(song) = get_json(&url, "NetEase").await? else {
        return Ok(None);
    };
    Ok(parse(&song, id, title, artist, duration))
}

fn parse(
    song: &Value,
    id: i64,
    title: &str,
    artist: &str,
    duration: Option<f64>,
) -> Option<LrcLyrics> {
    let lines = parse_lrc(song["lrc"]["lyric"].as_str()?);
    if !lines.iter().any(|line| !line.text.is_empty()) {
        return None;
    }
    Some(LrcLyrics {
        id,
        title: title.trim().to_owned(),
        artist: artist.trim().to_owned(),
        album: None,
        duration,
        instrumental: false,
        synced: true,
        lines,
        source: "netease".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timed_text_requires_at_least_one_non_empty_line() {
        let data = serde_json::json!({"lrc":{"lyric":"[00:01.00]First"}});
        let lyrics = parse(&data, 7, "Song", "Band", None).unwrap();
        assert_eq!(lyrics.source, "netease");
        assert_eq!(lyrics.id, 7);
        assert!(lyrics.synced);
        assert_eq!(lyrics.lines[0].time_ms, 1000);
        let empty = serde_json::json!({"lrc":{"lyric":"[00:01.00]"}});
        assert!(parse(&empty, 7, "Song", "Band", None).is_none());
    }

    #[test]
    fn netease_checks_artist_title_and_duration() {
        let data = serde_json::json!({"result":{"songs":[
            {"id":1,"name":"Test","artists":[{"name":"Other"}],"duration":180000},
            {"id":2,"name":"Test","artists":[{"name":"Band"}],"duration":240000},
            {"id":3,"name":"Test","artists":[{"name":"Band"}],"duration":181000}
        ]}});
        assert_eq!(netease_id(&data, "test", "band", Some(180.0)), Some(3));
        assert_eq!(netease_id(&data, "wrong", "band", None), None);
    }
}

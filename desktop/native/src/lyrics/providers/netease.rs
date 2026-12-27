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

use crate::lyrics::{
    http::{encode, get_json},
    lrc::plain_lines,
    LrcLyrics,
};

pub(crate) async fn lookup(
    title: &str,
    artist: &str,
    duration: Option<f64>,
) -> Result<Option<LrcLyrics>, String> {
    let url = format!(
        "https://api.lyrics.ovh/v1/{}/{}",
        encode(artist),
        encode(title)
    );
    let Some(data) = get_json(&url, "Lyrics.ovh").await? else {
        return Ok(None);
    };
    Ok(parse(&data, title, artist, duration))
}

fn parse(
    data: &serde_json::Value,
    title: &str,
    artist: &str,
    duration: Option<f64>,
) -> Option<LrcLyrics> {
    let lines = plain_lines(data["lyrics"].as_str()?);
    if lines.is_empty() {
        return None;
    }
    Some(LrcLyrics {
        id: 0,
        title: title.trim().to_owned(),
        artist: artist.trim().to_owned(),
        album: None,
        duration,
        instrumental: false,
        synced: false,
        lines,
        source: "ovh".into(),
    })
}

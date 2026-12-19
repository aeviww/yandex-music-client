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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn plain_text_preserves_breaks_and_metadata() {
        let data = json!({"lyrics":"First\n\nLast"});
        let lyrics = parse(&data, " Song ", " Band ", Some(180.0)).unwrap();
        assert_eq!(lyrics.title, "Song");
        assert_eq!(lyrics.artist, "Band");
        assert_eq!(lyrics.source, "ovh");
        assert_eq!(lyrics.lines.len(), 3);
        assert!(lyrics.lines[1].text.is_empty());
        assert!(!lyrics.synced);
        assert!(parse(&json!({"lyrics":" "}), "Song", "Band", None).is_none());
        assert!(parse(&json!({}), "Song", "Band", None).is_none());
    }
}

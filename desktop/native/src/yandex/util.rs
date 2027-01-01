use super::dto::{AlbumBriefDto, ArtistDto, TrackDto};
use super::raw::{YAlbum, YArtist, YTrack};

pub fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

pub fn val_to_id(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// The server's own explanation of a failure, ready to append to a message.
pub fn api_reason(body: &str) -> String {
    let body: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
    ["/error/message", "/errorDescription", "/error/name", "/error"]
        .iter()
        .filter_map(|path| body.pointer(path)?.as_str())
        .map(str::trim)
        .find(|text| !text.is_empty())
        .map(|text| format!(" · {}", text.chars().take(200).collect::<String>()))
        .unwrap_or_default()
}

pub fn img(uri: Option<&str>, size: &str) -> Option<String> {
    uri.filter(|u| !u.is_empty()).map(|u| {
        let replaced = u.replace("%%", size);
        if replaced.starts_with("http") {
            replaced
        } else {
            format!("https://{replaced}")
        }
    })
}

pub fn cover_url(uri: &Option<String>) -> Option<String> {
    img(uri.as_deref(), "200x200")
}

pub fn between<'a>(s: &'a str, a: &str, b: &str) -> Option<&'a str> {
    let start = s.find(a)? + a.len();
    let end = s[start..].find(b)? + start;
    Some(&s[start..end])
}

pub fn str_at(v: &serde_json::Value, path: &[&str]) -> Option<String> {
    let mut cur = v;
    for key in path {
        cur = cur.get(*key)?;
    }
    cur.as_str().map(|s| s.to_string())
}

pub fn map_artist(a: &YArtist) -> ArtistDto {
    let uri = a
        .cover
        .as_ref()
        .and_then(|c| c.uri.clone())
        .or_else(|| a.og_image.clone());
    ArtistDto {
        id: val_to_id(&a.id),
        name: a.name.clone().unwrap_or_default(),
        cover_url: img(uri.as_deref(), "200x200"),
    }
}

pub fn map_track(t: &YTrack) -> TrackDto {
    let album = t.albums.first();
    let cover_uri = t
        .cover_uri
        .clone()
        .or_else(|| album.and_then(|a| a.cover_uri.clone()));
    let smart_duration = t
        .smart_preview_params
        .as_ref()
        .and_then(|params| params.duration_ms);
    let smart_preview = smart_duration.is_some()
        || t.special_audio_resources
            .iter()
            .any(|resource| resource == "smart_preview");
    let id = val_to_id(&t.id);
    let mut artists: Vec<_> = t.artists.iter().map(map_artist).collect();
    // Uploaded tracks are identified by UUID; catalog tracks are numeric.
    let uploaded = id.contains('-') && !id.contains(':');
    if uploaded {
        if let Some(name) = t.ugc_artist_name.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
            if !artists.iter().any(|artist| artist.name == name) {
                artists = vec![ArtistDto { id: String::new(), name: name.into(), cover_url: None }];
            }
        }
    }
    TrackDto {
        uploaded,
        uploader: t.user_info.as_ref().and_then(|user| user.uid),
        id,
        title: t.title.clone().unwrap_or_default(),
        artists,
        album_id: album.map(|a| val_to_id(&a.id)).filter(|id| !id.is_empty()),
        album_title: album.and_then(|a| a.title.clone()),
        cover_url: cover_url(&cover_uri),
        video_url: t
            .background_video_uri
            .clone()
            .or_else(|| album.and_then(|a| a.background_video_url.clone())),
        cover_url_large: img(cover_uri.as_deref(), "1000x1000"),
        duration_ms: t.duration_ms,
        preview_duration_ms: smart_duration.or(t.preview_duration_ms),
        smart_preview,
        available: t.available.unwrap_or(true),
    }
}

pub fn map_album_brief(a: &YAlbum) -> AlbumBriefDto {
    AlbumBriefDto {
        id: val_to_id(&a.id),
        title: a.title.clone().unwrap_or_default(),
        artist: a
            .artists
            .first()
            .and_then(|ar| ar.name.clone())
            .unwrap_or_default(),
        cover_url: cover_url(&a.cover_uri),
        year: a.year,
    }
}

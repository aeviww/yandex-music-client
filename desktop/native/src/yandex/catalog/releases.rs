use super::*;

impl Yandex {
    pub async fn album(&self, album_id: &str) -> Result<AlbumPageDto, String> {
        let result = self
            .get_result(&format!("/albums/{album_id}/with-tracks"))
            .await?;

        let title = result
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("Альбом")
            .to_string();
        let cover = result
            .get("coverUri")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .or_else(|| str_at(&result, &["cover", "uri"]));
        let color = str_at(&result, &["cover", "color"]);

        let artists = result
            .get("artists")
            .and_then(|a| a.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|raw| serde_json::from_value::<YArtist>(raw.clone()).ok())
                    .map(|a| map_artist(&a))
                    .collect()
            })
            .unwrap_or_default();

        let mut tracks = Vec::new();
        if let Some(volumes) = result.get("volumes").and_then(|v| v.as_array()) {
            for volume in volumes {
                if let Some(arr) = volume.as_array() {
                    for raw in arr {
                        if let Ok(t) = serde_json::from_value::<YTrack>(raw.clone()) {
                            tracks.push(map_track(&t));
                        }
                    }
                }
            }
        }

        Ok(AlbumPageDto {
            id: album_id.to_string(),
            title,
            cover_url: img(cover.as_deref(), "400x400"),
            color,
            year: result.get("year").and_then(|v| v.as_i64()),
            genre: result
                .get("genre")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            artists,
            tracks,
        })
    }

    pub async fn track_info(&self, track_id: &str) -> Result<TrackInfoDto, String> {
        let result = self
            .get_result(&format!("/tracks?track-ids={track_id}"))
            .await?;
        let item = result
            .get(0)
            .cloned()
            .ok_or_else(|| "Трек не найден".to_string())?;

        let text = |value: Option<&serde_json::Value>| -> Option<String> {
            value
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        };

        let names = |value: Option<&serde_json::Value>| -> Vec<String> {
            value
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| match x {
                            serde_json::Value::String(s) => Some(s.trim().to_string()),
                            other => other
                                .get("name")
                                .and_then(|n| n.as_str())
                                .map(|s| s.trim().to_string()),
                        })
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<String>>()
                })
                .unwrap_or_default()
        };

        let split = |value: Option<String>| -> Vec<String> {
            value
                .map(|s| {
                    s.split(|c| c == ',' || c == ';')
                        .map(|p| p.trim().to_string())
                        .filter(|p| !p.is_empty())
                        .collect::<Vec<String>>()
                })
                .unwrap_or_default()
        };

        let meta = item.get("metaData");
        let album = item.get("albums").and_then(|a| a.get(0)).cloned();

        let mut release_date = text(item.get("releaseDate")).or_else(|| {
            album
                .as_ref()
                .and_then(|a| text(a.get("releaseDate")))
                .or_else(|| {
                    album
                        .as_ref()
                        .and_then(|a| text(a.get("originalReleaseDate")))
                })
        });

        let mut source = major_name(item.get("major"))
            .or_else(|| major_name(album.as_ref().and_then(|a| a.get("major"))));

        let mut labels = names(item.get("labels"));
        if labels.is_empty() {
            labels = names(album.as_ref().and_then(|a| a.get("labels")));
        }
        if labels.is_empty() || release_date.is_none() || source.is_none() {
            let album_id = album
                .as_ref()
                .and_then(|a| a.get("id"))
                .and_then(|id| match id {
                    serde_json::Value::Number(n) => Some(n.to_string()),
                    serde_json::Value::String(s) => Some(s.clone()),
                    _ => None,
                });
            if let Some(album_id) = album_id {
                if let Ok(full) = self.get_result(&format!("/albums/{album_id}")).await {
                    if labels.is_empty() {
                        labels = names(full.get("labels"));
                    }
                    if release_date.is_none() {
                        release_date = text(full.get("releaseDate"))
                            .or_else(|| text(full.get("originalReleaseDate")));
                    }
                    if source.is_none() {
                        source = major_name(full.get("major"))
                            .or_else(|| distributor(full.get("labels")));
                    }
                }
            }
        }

        if source.is_none() {
            source = distributor(item.get("labels"))
                .or_else(|| distributor(album.as_ref().and_then(|a| a.get("labels"))));
        }

        Ok(TrackInfoDto {
            track_id: track_id.to_string(),
            title: text(item.get("title")).unwrap_or_default(),
            version: text(item.get("version")),
            label: if labels.is_empty() {
                None
            } else {
                Some(labels.join(", "))
            },
            source,
            artists: names(item.get("artists")),
            composers: split(text(meta.and_then(|m| m.get("composer")))),
            lyricists: split(text(meta.and_then(|m| m.get("lyricist")))),
            album: album
                .as_ref()
                .and_then(|a| text(a.get("title")))
                .or_else(|| text(meta.and_then(|m| m.get("album")))),
            year: album
                .as_ref()
                .and_then(|a| a.get("year"))
                .and_then(|y| y.as_i64()),
            release_date,
            genre: album.as_ref().and_then(|a| text(a.get("genre"))),
            duration_ms: item.get("durationMs").and_then(|d| d.as_i64()),
            explicit: text(item.get("contentWarning")).is_some(),
        })
    }

    pub async fn track(&self, track_id: &str) -> Result<TrackDto, String> {
        let result = self
            .get_result(&format!("/tracks?track-ids={track_id}"))
            .await?;
        let list: Vec<YTrack> = serde_json::from_value(result).map_err(|e| e.to_string())?;
        list.first()
            .map(map_track)
            .ok_or_else(|| "Трек не найден".to_string())
    }
}

fn major_name(value: Option<&serde_json::Value>) -> Option<String> {
    let raw = value
        .and_then(|m| m.get("name"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())?;

    let upper = raw.to_uppercase();
    if matches!(
        upper.as_str(),
        "UNKNOWN" | "NO_MAJOR" | "NOMAJOR" | "NONE" | "OTHER" | "-"
    ) {
        return None;
    }

    let pretty = match upper.as_str() {
        "WARNER" => "Warner Music",
        "UNIVERSAL" => "Universal Music",
        "SONY" => "Sony Music",
        "BELIEVE" => "Believe",
        "MERLIN" => "Merlin",
        "ORCHARD" => "The Orchard",
        "FRESHTUNES" => "FreshTunes",
        "DISTROKID" => "DistroKid",
        "NATIONAL" => "Национальное музыкальное издательство",
        _ => raw,
    };
    Some(pretty.to_string())
}

fn distributor(value: Option<&serde_json::Value>) -> Option<String> {
    let items = value.and_then(|v| v.as_array())?;
    let names: Vec<String> = items
        .iter()
        .filter(|item| {
            item.get("type")
                .and_then(|t| t.as_str())
                .map(|t| t.eq_ignore_ascii_case("distributor"))
                .unwrap_or(false)
        })
        .filter_map(|item| item.get("name").and_then(|n| n.as_str()))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    if names.is_empty() {
        None
    } else {
        Some(names.join(", "))
    }
}

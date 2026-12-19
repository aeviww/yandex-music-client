use crate::network::CheckedRequest;
use super::*;

#[derive(serde::Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct YRotorSession {
    radio_session_id: Option<String>,
    batch_id: Option<String>,
    sequence: Vec<YTrackWrap>,
}

impl Yandex {
    pub async fn wave_session(
        &self,
        station: &str,
        session_id: Option<&str>,
        queue: &[String],
        seeds: Option<&[String]>,
        track_to_start_from: Option<&str>,
    ) -> Result<WaveResponse, String> {
        let (path, body) = match session_id {
            Some(sid) => (
                format!("/rotor/session/{sid}/tracks"),
                serde_json::json!({ "queue": queue }),
            ),
            None => {
                let mut seeds_vec: Vec<String> = Vec::new();
                if let Some(custom_seeds) = seeds {
                    for s in custom_seeds {
                        let trimmed = s.trim();
                        if !trimmed.is_empty() && !seeds_vec.contains(&trimmed.to_string()) {
                            seeds_vec.push(trimmed.to_string());
                        }
                    }
                }
                if !seeds_vec.iter().any(|s| s == station) {
                    seeds_vec.insert(0, station.to_string());
                }

                let mut payload = serde_json::json!({
                    "seeds": seeds_vec,
                    "includeTracksInResponse": true,
                });
                if let Some(track_from) = track_to_start_from {
                    let trimmed = track_from.trim();
                    if !trimmed.is_empty() {
                        payload["trackToStartFrom"] = serde_json::json!(trimmed);
                    }
                }
                ("/rotor/session/new".to_string(), payload)
            }
        };
        let result = self.post_value(&path, body).await?;
        let parsed: YRotorSession =
            serde_json::from_value(result).map_err(|e| e.to_string())?;
        let tracks = parsed
            .sequence
            .iter()
            .filter_map(|w| w.track.as_ref())
            .map(map_track)
            .collect();
        Ok(WaveResponse {
            station_id: station.to_string(),
            radio_session_id: parsed
                .radio_session_id
                .or_else(|| session_id.map(|s| s.to_string())),
            batch_id: parsed.batch_id,
            tracks,
        })
    }

    pub async fn wheel(&self) -> Result<Vec<WheelItemDto>, String> {
        let value = self.post_json("/wheel/new").await?;
        let mut out = Vec::new();
        let items = match value.get("items").and_then(|i| i.as_array()) {
            Some(arr) => arr,
            None => return Ok(out),
        };

        for item in items {
            let kind_raw = item
                .get("type")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_uppercase();
            let id = item
                .get("id")
                .map(val_to_id)
                .unwrap_or_default();
            let data = item.get("data");
            let item_desc = item.get("description").and_then(|v| v.as_str());

            match kind_raw.as_str() {
                "WAVE" => {
                    let wave = data.and_then(|d| d.get("wave"));
                    let agent = data.and_then(|d| d.get("agent"));
                    let seed = wave
                        .and_then(|w| w.get("seeds"))
                        .and_then(|s| s.as_array())
                        .and_then(|a| a.first())
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| id.clone());
                    out.push(WheelItemDto {
                        id: id.clone(),
                        kind: "wave".to_string(),
                        name: wave
                            .and_then(|w| w.get("name"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("Волна")
                            .to_string(),
                        description: wave
                            .and_then(|w| w.get("description"))
                            .and_then(|v| v.as_str())
                            .or(item_desc)
                            .map(|s| s.to_string()),
                        cover_url: img(
                            agent
                                .and_then(|a| str_at(a, &["cover", "uri"]))
                                .as_deref(),
                            "400x400",
                        ),
                        color: agent.and_then(|a| str_at(a, &["cover", "color"])),
                        station: Some(seed),
                        artists: Vec::new(),
                    });
                }
                "ALBUM" => {
                    let album = data.and_then(|d| d.get("album"));
                    let artists = data
                        .and_then(|d| d.get("artists"))
                        .and_then(|a| a.as_array())
                        .map(|arr| {
                            arr.iter()
                                .map(|a| ArtistDto {
                                    id: a.get("id").map(val_to_id).unwrap_or_default(),
                                    name: a
                                        .get("name")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or_default()
                                        .to_string(),
                                    cover_url: img(
                                        str_at(a, &["cover", "uri"])
                                            .or_else(|| str_at(a, &["ogImage"]))
                                            .as_deref(),
                                        "200x200",
                                    ),
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let album_id = album
                        .and_then(|a| a.get("id"))
                        .map(val_to_id)
                        .unwrap_or_else(|| id.clone());
                    out.push(WheelItemDto {
                        id: album_id,
                        kind: "album".to_string(),
                        name: album
                            .and_then(|a| a.get("title"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("Альбом")
                            .to_string(),
                        description: item_desc.map(|s| s.to_string()),
                        cover_url: img(
                            album.and_then(|a| str_at(a, &["cover", "uri"])).as_deref(),
                            "400x400",
                        ),
                        color: album.and_then(|a| str_at(a, &["cover", "color"])),
                        station: None,
                        artists,
                    });
                }
                "ARTIST" => {
                    let artist = data.and_then(|d| d.get("artist"));
                    let artist_id = artist
                        .and_then(|a| a.get("id"))
                        .map(val_to_id)
                        .unwrap_or_else(|| id.clone());
                    out.push(WheelItemDto {
                        id: artist_id,
                        kind: "artist".to_string(),
                        name: artist
                            .and_then(|a| a.get("name"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("Артист")
                            .to_string(),
                        description: item_desc.map(|s| s.to_string()),
                        cover_url: img(
                            artist.and_then(|a| str_at(a, &["cover", "uri"])).as_deref(),
                            "400x400",
                        ),
                        color: artist.and_then(|a| str_at(a, &["cover", "color"])),
                        station: None,
                        artists: Vec::new(),
                    });
                }
                _ => {}
            }
        }

        Ok(out)
    }

    pub async fn station_info(&self, station: &str) -> Result<StationInfoDto, String> {
        let result = self
            .get_result(&format!("/rotor/station/{station}/info"))
            .await?;
        let value = match result {
            serde_json::Value::Array(items) => items
                .into_iter()
                .next()
                .ok_or_else(|| "empty station info".to_string())?,
            other => other,
        };

        let station_obj = value.get("station").unwrap_or(&value);
        let settings2 = value
            .get("settings2")
            .or_else(|| station_obj.get("settings2"))
            .unwrap_or(&serde_json::Value::Null);
        let settings1 = value
            .get("settings")
            .or_else(|| station_obj.get("settings"))
            .unwrap_or(&serde_json::Value::Null);
        let restrictions2 = station_obj
            .get("restrictions2")
            .or_else(|| value.get("restrictions2"))
            .unwrap_or(&serde_json::Value::Null);
        let restrictions1 = station_obj
            .get("restrictions")
            .or_else(|| value.get("restrictions"))
            .unwrap_or(&serde_json::Value::Null);

        let pick_setting = |key: &str| {
            setting_value(settings2, key).or_else(|| setting_value(settings1, key))
        };
        let pick_options = |key: &str| {
            let opts = enum_options(restrictions2, key);
            if opts.is_empty() {
                enum_options(restrictions1, key)
            } else {
                opts
            }
        };

        Ok(StationInfoDto {
            id: station.to_string(),
            name: station_obj
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or(station)
                .to_string(),
            language: pick_setting("language"),
            mood_energy: pick_setting("moodEnergy"),
            diversity: pick_setting("diversity"),
            languages: pick_options("language"),
            moods: pick_options("moodEnergy"),
            diversities: pick_options("diversity"),
        })
    }

    pub async fn set_station_settings(
        &self,
        station: &str,
        language: Option<&str>,
        mood_energy: Option<&str>,
        diversity: Option<&str>,
    ) -> Result<bool, String> {
        let base_body = serde_json::json!({
            "moodEnergy": mood_energy.unwrap_or("all"),
            "diversity": diversity.unwrap_or("default"),
            "language": language.unwrap_or("any"),
        });
        let v3_body = serde_json::json!({
            "moodEnergy": mood_energy.unwrap_or("all"),
            "diversity": diversity.unwrap_or("default"),
            "language": language.unwrap_or("any"),
            "type": "rotor",
        });

        let attempts = [
            (format!("{BASE}/rotor/station/{station}/settings2"), &base_body),
            (format!("{BASE}/rotor/station/{station}/settings3"), &v3_body),
            (format!("{BASE}/rotor/station/{station}/settings"), &base_body),
        ];

        let mut last_status = String::from("unknown");
        for (url, payload) in attempts {
            if let Ok(resp) = self
                .http
                .post(&url)
                .header("Authorization", self.auth())
                .header("X-Yandex-Music-Client", MUSIC_CLIENT)
                .json(payload)
                .send_checked("Данные Яндекс Музыки")
                .await
            {
                let status = resp.status();
                if status.is_success() {
                    let ok = resp
                        .json::<serde_json::Value>()
                        .await
                        .map(|v| v.get("error").is_none())
                        .unwrap_or(true);
                    if ok {
                        return Ok(true);
                    }
                }
                last_status = status.to_string();
            }
        }

        Err(format!("station settings failed: {last_status}"))
    }

    pub async fn feedback(
        &self,
        station: &str,
        session_id: Option<&str>,
        kind: &str,
        track_id: Option<&str>,
        batch_id: Option<&str>,
        total: Option<f64>,
        timestamp: Option<&str>,
    ) -> Result<bool, String> {
        let (url, is_session) = match session_id {
            Some(sid) if !sid.trim().is_empty() => (
                format!("{BASE}/rotor/session/{sid}/feedback"),
                true,
            ),
            _ => (
                format!("{BASE}/rotor/station/{station}/feedback"),
                false,
            ),
        };

        let mut final_url = url;
        if let Some(b) = batch_id {
            if !b.trim().is_empty() {
                final_url.push_str(&format!("?batch-id={b}"));
            }
        }

        let ts = timestamp
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default();
                format_iso_timestamp(now.as_secs())
            });

        let body = if is_session {
            let mut event = serde_json::json!({
                "type": kind,
                "timestamp": ts,
            });
            if let Some(t) = track_id {
                event["trackId"] = serde_json::json!(t);
            }
            if let Some(s) = total {
                event["totalPlayedSeconds"] = serde_json::json!(s);
            }

            let mut session_body = serde_json::json!({
                "event": event,
                "from": "mashiro",
            });
            if let Some(b) = batch_id {
                session_body["batchId"] = serde_json::json!(b);
            }
            session_body
        } else {
            let mut flat_body = serde_json::json!({
                "type": kind,
                "timestamp": ts,
                "from": "mashiro",
            });
            if let Some(t) = track_id {
                flat_body["trackId"] = serde_json::json!(t);
            }
            if let Some(b) = batch_id {
                flat_body["batchId"] = serde_json::json!(b);
            }
            if let Some(s) = total {
                flat_body["totalPlayedSeconds"] = serde_json::json!(s);
            }
            flat_body
        };

        let resp = self
            .http
            .post(&final_url)
            .header("Authorization", self.auth())
            .header("X-Yandex-Music-Client", MUSIC_CLIENT)
            .json(&body)
            .send_checked("Данные Яндекс Музыки")
            .await
            .map_err(|e| e.to_string())?;

        // If session feedback failed, and station is not a contextual seed (e.g. user:onyourwave), attempt fallback
        if !resp.status().is_success() && is_session && !station.contains(':') && !station.is_empty() {
            let mut fallback_url = format!("{BASE}/rotor/station/{station}/feedback");
            if let Some(b) = batch_id {
                fallback_url.push_str(&format!("?batch-id={b}"));
            }
            let _ = self
                .http
                .post(fallback_url)
                .header("Authorization", self.auth())
                .header("X-Yandex-Music-Client", MUSIC_CLIENT)
                .json(&body)
                .send_checked("Данные Яндекс Музыки")
                .await;
        }

        Ok(resp.status().is_success())
    }

    pub async fn stations(&self) -> Result<Vec<StationDto>, String> {
        let result = self.get_result("/rotor/stations/dashboard").await?;
        let mut out = Vec::new();
        if let Some(arr) = result.get("stations").and_then(|s| s.as_array()) {
            for item in arr {
                let st = item.get("station").unwrap_or(item);
                let id_obj = st.get("id");
                let kind = id_obj
                    .and_then(|i| i.get("type"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let tag = id_obj
                    .and_then(|i| i.get("tag"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if kind.is_empty() || tag.is_empty() {
                    continue;
                }
                let icon = st.get("icon");
                out.push(StationDto {
                    id: format!("{kind}:{tag}"),
                    name: st
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Станция")
                        .to_string(),
                    color: icon
                        .and_then(|i| i.get("backgroundColor"))
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    icon_url: img(
                        icon.and_then(|i| i.get("imageUrl")).and_then(|v| v.as_str()),
                        "200x200",
                    ),
                });
            }
        }
        Ok(out)
    }
}

fn setting_value(settings: &serde_json::Value, key: &str) -> Option<String> {
    settings
        .get(key)
        .and_then(|v| v.as_str())
        .map(|v| v.to_string())
}

fn enum_options(restrictions: &serde_json::Value, key: &str) -> Vec<StationOptionDto> {
    restrictions
        .get(key)
        .and_then(|v| v.get("possibleValues"))
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let value = item.get("value").and_then(|v| v.as_str())?;
                    let name = item
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or(value)
                        .to_string();
                    let serialized_seed = item
                        .get("serializedSeed")
                        .or_else(|| item.get("serialized_seed"))
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string())
                        .or_else(|| {
                            match key {
                                "moodEnergy" => Some(format!("settingMoodEnergy:{value}")),
                                "diversity" => Some(format!("settingDiversity:{value}")),
                                "language" => Some(format!("settingLanguage:{value}")),
                                _ => None,
                            }
                        });
                    let unspecified = item
                        .get("unspecified")
                        .and_then(|v| v.as_bool())
                        .or_else(|| {
                            if value == "all"
                                || value == "any"
                                || value == "default"
                                || name == "Любое"
                                || name == "Любой"
                            {
                                Some(true)
                            } else {
                                Some(false)
                            }
                        });
                    Some(StationOptionDto {
                        value: value.to_string(),
                        name,
                        serialized_seed,
                        unspecified,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn format_iso_timestamp(epoch_secs: u64) -> String {
    let days = epoch_secs / 86400;
    let rem_secs = epoch_secs % 86400;
    let hours = rem_secs / 3600;
    let minutes = (rem_secs % 3600) / 60;
    let seconds = rem_secs % 60;

    let z = days as i64 + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };

    format!("{y:04}-{m:02}-{d:02}T{hours:02}:{minutes:02}:{seconds:02}Z")
}

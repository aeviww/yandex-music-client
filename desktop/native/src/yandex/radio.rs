use super::*;
use crate::network::CheckedRequest;

#[derive(serde::Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct YRotorSession {
    radio_session_id: Option<String>,
    batch_id: Option<String>,
    sequence: Option<Vec<YTrackWrap>>,
    terminated: Option<bool>,
    unknown_session: Option<bool>,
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
        if let Some(sid) = session_id {
            return self.rotor_wave(
                station, Some(sid), &format!("/rotor/session/{sid}/tracks"),
                serde_json::json!({ "queue": queue }),
            ).await;
        }
        let mut seeds_vec = Vec::new();
        let fallback = wave_seeds(station);
        for seed in seeds.unwrap_or(&fallback).iter().map(|seed| seed.trim()) {
            if !seed.is_empty() && !seeds_vec.contains(&seed) {
                seeds_vec.push(seed);
            }
        }
        if seeds_vec.is_empty() {
            return Err("Не указана тема волны".into());
        }
        let mut payload = serde_json::json!({
            "seeds": seeds_vec,
            "queue": queue,
            "includeTracksInResponse": true,
        });
        if let Some(track) = track_to_start_from.map(str::trim).filter(|s| !s.is_empty()) {
            payload["trackToStartFrom"] = serde_json::json!(track);
        }
        self.rotor_wave(station, None, "/rotor/session/new", payload).await
    }

    async fn rotor_wave(
        &self, station: &str, session_id: Option<&str>, path: &str, payload: serde_json::Value,
    ) -> Result<WaveResponse, String> {
        let result = self.post_value(path, payload).await?;
        let parsed: YRotorSession = serde_json::from_value(result).map_err(|e| e.to_string())?;
        let tracks = parsed.sequence.unwrap_or_default().iter()
            .filter_map(|item| item.track.as_ref())
            .filter(|track| track.available != Some(false))
            .map(map_track)
            .collect();
        Ok(WaveResponse {
            station_id: station.to_owned(),
            radio_session_id: parsed.radio_session_id.filter(|id| !id.is_empty())
                .or_else(|| session_id.map(str::to_owned)),
            batch_id: parsed.batch_id,
            stale: parsed.terminated == Some(true) || parsed.unknown_session == Some(true),
            tracks,
        })
    }

    pub async fn station_info(&self, station: &str) -> Result<StationInfoDto, String> {
        let seeds = wave_seeds(station);
        let station = seeds.first().ok_or("Не указана тема волны")?;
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

        let pick_setting =
            |key: &str| setting_value(settings2, key).or_else(|| setting_value(settings1, key));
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
        let seeds = wave_seeds(station);
        let station = seeds.first().ok_or("Не указана тема волны")?;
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
            (
                format!("{BASE}/rotor/station/{station}/settings2"),
                &base_body,
            ),
            (
                format!("{BASE}/rotor/station/{station}/settings3"),
                &v3_body,
            ),
            (
                format!("{BASE}/rotor/station/{station}/settings"),
                &base_body,
            ),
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
        if let Some(session) = session_id.filter(|id| !id.is_empty()) {
            return self.wave_feedback(session, kind, track_id, batch_id, total, None, timestamp).await;
        }
        let timestamp = timestamp.map(str::to_owned).unwrap_or_else(wave_timestamp);
        let mut event = serde_json::json!({ "type": kind, "timestamp": timestamp, "from": "mashiro" });
        if let Some(track) = track_id { event["trackId"] = serde_json::json!(track); }
        if let Some(seconds) = total { event["totalPlayedSeconds"] = serde_json::json!(seconds); }
        let url = format!("{BASE}/rotor/station/{station}/feedback");
        let mut request = self.http.post(url);
        if let Some(batch) = batch_id {
            request = request.query(&[("batch-id", batch)]);
        }
        let response = request
            .header("Authorization", self.auth())
            .header("X-Yandex-Music-Client", MUSIC_CLIENT)
            .json(&event)
            .send_checked("Данные Яндекс Музыки")
            .await
            .map_err(|error| error.to_string())?;
        Ok(response.status().is_success())
    }

    pub(crate) async fn wave_feedback(
        &self,
        session: &str,
        kind: &str,
        track: Option<&str>,
        batch: Option<&str>,
        played: Option<f64>,
        track_length: Option<f64>,
        timestamp: Option<&str>,
    ) -> Result<bool, String> {
        let timestamp = timestamp.map(str::to_owned).unwrap_or_else(wave_timestamp);
        let mut event = serde_json::json!({ "type": kind, "timestamp": timestamp });
        if kind == "radioStarted" { event["from"] = serde_json::json!("mashiro"); }
        if let Some(track) = track { event["trackId"] = serde_json::json!(track); }
        if let Some(seconds) = played { event["totalPlayedSeconds"] = serde_json::json!(seconds); }
        if let Some(length) = track_length { event["trackLengthSeconds"] = serde_json::json!(length); }
        self.post_document(
            &format!("/rotor/session/{session}/feedback"),
            serde_json::json!({ "event": event, "batchId": batch, "from": "mashiro" }),
        ).await.map(|_| true)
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
                        icon.and_then(|i| i.get("imageUrl"))
                            .and_then(|v| v.as_str()),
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
                        .or_else(|| match key {
                            "moodEnergy" => Some(format!("settingMoodEnergy:{value}")),
                            "diversity" => Some(format!("settingDiversity:{value}")),
                            "language" => Some(format!("settingLanguage:{value}")),
                            _ => None,
                        });
                    let unspecified =
                        item.get("unspecified")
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

fn wave_timestamp() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}
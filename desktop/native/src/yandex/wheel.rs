use super::{img, ArtistDto, WheelItemDto, Yandex, BASE};
use crate::network::CheckedRequest;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashSet;

const WHEEL_SEEDS: &str = "wheel-seeds:";

// A station identifier is also used in the station-info URL. Don't interpret
// path/query separators or the synthetic prefix as part of an API seed.
fn normal_seeds<'a>(seeds: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut seen = HashSet::new();
    seeds
        .into_iter()
        .map(str::trim)
        .filter(|seed| {
            !seed.is_empty()
                && *seed != "."
                && *seed != ".."
                && !seed.starts_with(WHEEL_SEEDS)
                && !seed.contains(['/', '\\', '?', '#', '%'])
                && !seed.chars().any(char::is_control)
                && seen.insert(*seed)
        })
        .map(str::to_owned)
        .collect()
}

fn wheel_station<'a>(seeds: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let seeds = normal_seeds(seeds);
    match seeds.as_slice() {
        [] => None,
        [only] => Some(only.clone()),
        _ => serde_json::to_string(&seeds)
            .ok()
            .map(|payload| format!("{WHEEL_SEEDS}{payload}")),
    }
}

pub(crate) fn wave_seeds(station: &str) -> Vec<String> {
    let station = station.trim();
    if let Some(payload) = station.strip_prefix(WHEEL_SEEDS) {
        let seeds: Vec<String> = serde_json::from_str(payload).unwrap_or_default();
        normal_seeds(seeds.iter().map(String::as_str))
    } else {
        normal_seeds([station])
    }
}

#[derive(Clone)]
pub(crate) struct WheelItemRef {
    wheel_id: String,
    kind: String,
    id: String,
    position: usize,
}

impl WheelItemRef {
    pub(crate) fn view_key(&self) -> (String, String, String) {
        (self.wheel_id.clone(), self.kind.clone(), self.id.clone())
    }

    pub(crate) fn event(&self, clicked: bool) -> Value {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        json!({
            "wheelId": self.wheel_id, "timestamp": timestamp,
            "eventType": if clicked { "CLICK" } else { "VIEW" },
            "item": { "type": self.kind, "id": self.id },
            "position": self.position
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WheelSource {
    Personalized,
    Legacy,
    Contexts,
}

pub(crate) struct WheelLoad {
    pub(crate) items: Vec<WheelItemDto>,
    pub(crate) shake: Option<WheelItemRef>,
    pub(crate) source: WheelSource,
}

#[derive(Deserialize)]
struct Wheel {
    #[serde(rename = "wheelId")]
    wheel_id: Option<String>,
    items: Option<Vec<Value>>,
}

impl Yandex {
    pub async fn wheel(&self) -> Result<Vec<WheelItemDto>, String> {
        self.wheel_with_context(json!({}), Vec::new())
            .await
            .map(|wheel| wheel.items)
    }

    pub(crate) async fn wheel_with_context(
        &self,
        context: Value,
        feedbacks: Vec<Value>,
    ) -> Result<WheelLoad, String> {
        let mut last_error = "Яндекс Музыка не вернула миксы".to_owned();
        let mut picks = Vec::new();
        let mut shake = None;
        let mut last_source = WheelSource::Personalized;

        // The current wheel and actual on-screen interactions go with the
        // documented body. Retain the old request only for API compatibility.
        for (body, source) in [
            (
                json!({"context": context, "feedbacks": feedbacks}),
                WheelSource::Personalized,
            ),
            (json!({}), WheelSource::Legacy),
        ] {
            let response = self
                .http
                .post(format!("{BASE}/wheel/new"))
                .header("Authorization", self.auth())
                .timeout(std::time::Duration::from_secs(8))
                .json(&body)
                .send_checked("Данные Яндекс Музыки")
                .await?;
            let status = response.status();
            if !status.is_success() {
                last_error = format!("Ошибка загрузки миксов: HTTP {}", status.as_u16());
                if matches!(status.as_u16(), 401 | 403 | 429) {
                    return Err(last_error);
                }
                if !matches!(status.as_u16(), 400 | 404 | 415 | 422) {
                    break;
                }
                continue;
            }

            match response
                .json::<Value>()
                .await
                .map_err(|_| "Некорректный ответ рекомендаций Яндекс Музыки".to_owned())
                .and_then(|document| wheel_items(document, source))
            {
                Ok(wheel) if has_mixes(&wheel.items) => return Ok(wheel),
                Ok(wheel) => {
                    if wheel.shake.is_some() {
                        shake = wheel.shake;
                    }
                    if !wheel.items.is_empty() {
                        picks = wheel.items;
                        last_source = wheel.source;
                    }
                    last_error = "Яндекс Музыка не вернула миксы".into();
                }
                Err(error) => last_error = error,
            }
        }

        // Real contexts are a useful static fallback, not an updated wheel.
        if let Ok(settings) = self
            .get_json("/rotor/wave/settings?seeds=user%3Aonyourwave")
            .await
        {
            let contexts = wave_contexts(settings);
            if !contexts.is_empty() {
                picks.extend(contexts);
                return Ok(WheelLoad {
                    items: unique_items(picks),
                    shake,
                    source: WheelSource::Contexts,
                });
            }
        }
        if !picks.is_empty() {
            return Ok(WheelLoad {
                items: picks,
                shake,
                source: last_source,
            });
        }
        Err(last_error)
    }
}

fn has_mixes(items: &[WheelItemDto]) -> bool {
    items.iter().any(|item| {
        item.station
            .as_deref()
            .is_some_and(|station| station != "user:onyourwave")
    })
}

fn unique_items(items: Vec<WheelItemDto>) -> Vec<WheelItemDto> {
    let mut seen = HashSet::new();
    items
        .into_iter()
        .filter(|item| {
            let key = item.station.as_ref().unwrap_or(&item.id);
            seen.insert((item.kind.clone(), key.clone()))
        })
        .collect()
}

fn wheel_items(response: Value, source: WheelSource) -> Result<WheelLoad, String> {
    let response = if response.get("items").is_some() {
        &response
    } else {
        response.get("result").unwrap_or(&response)
    };
    let wheel: Wheel = serde_json::from_value(response.clone())
        .map_err(|_| "Некорректный ответ рекомендаций Яндекс Музыки".to_owned())?;
    let wheel_id = wheel
        .wheel_id
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty());
    let mut shake = None;
    let mut items = Vec::new();
    for (position, item) in wheel.items.unwrap_or_default().iter().enumerate() {
        // Preserve the wire card ID; the DTO's id may instead be an album
        // or artist ID and must never be used for wheel feedback.
        let reference = (|| {
            Some(WheelItemRef {
                wheel_id: wheel_id?.to_owned(),
                kind: text(item, "type")?.to_owned(),
                id: text(item, "id")?.to_owned(),
                position,
            })
        })();
        if is_shake_card(item) {
            if shake.is_none() {
                shake = reference;
            }
            continue;
        }
        if let Some(mut item) = wheel_item(item) {
            item.feedback = reference;
            items.push(item);
        }
    }
    Ok(WheelLoad {
        items: unique_items(items),
        shake,
        source,
    })
}

fn is_shake_card(item: &Value) -> bool {
    let kind = text(item, "type").unwrap_or_default();
    if !kind.eq_ignore_ascii_case("WAVE") && !kind.eq_ignore_ascii_case("SETTING") {
        return false;
    }
    let Some(data) = item.get("data") else {
        return false;
    };
    let title = data
        .get("wave")
        .and_then(|wave| text(wave, "name"))
        .or_else(|| text(data, "title"))
        .unwrap_or_default();
    matches!(
        title.to_lowercase().as_str(),
        "встряхнуть" | "встряхнуть волну" | "встряхнуть мою волну"
    )
}

fn wave_contexts(response: Value) -> Vec<WheelItemDto> {
    let Some(blocks) = response.get("blocks").and_then(Value::as_array) else {
        return Vec::new();
    };
    unique_items(
        blocks
            .iter()
            .filter(|block| {
                text(block, "type").is_some_and(|kind| kind.eq_ignore_ascii_case("contexts"))
            })
            .filter_map(|block| block.get("items").and_then(Value::as_array))
            .flatten()
            .filter_map(|station| {
                let id = station.get("id")?;
                let kind = text(id, "type")?;
                let tag = text(id, "tag")?;
                let seed = wheel_station([format!("{kind}:{tag}").as_str()])?;
                if seed == "user:onyourwave" {
                    return None;
                }
                Some(WheelItemDto {
                    id: seed.clone(),
                    kind: "wave".into(),
                    name: text(station, "name")?.into(),
                    description: Some("Контекст Яндекс Музыки".into()),
                    cover_url: img(
                        station
                            .pointer("/icon/imageUrl")
                            .and_then(Value::as_str)
                            .or_else(|| text(station, "fullImageUrl")),
                        "400x400",
                    ),
                    color: station
                        .pointer("/icon/backgroundColor")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    station: Some(seed),
                    artists: Vec::new(),
                    feedback: None,
                })
            })
            .collect(),
    )
}

fn wheel_item(item: &Value) -> Option<WheelItemDto> {
    let kind = text(item, "type")?.to_ascii_uppercase();
    let data = item.get("data")?;
    let description = text(item, "description").or_else(|| text(data, "description"));
    let data_cover = data.get("cover");

    let (id, name, description, cover, station, artists) = match kind.as_str() {
        "WAVE" => {
            let wave = data.get("wave")?;
            let name = text(wave, "name")
                .or_else(|| text(data, "title"))
                .unwrap_or("Волна");
            // CONTROL is only a rendering style, not an action type.
            // Ignore the old client's known action cards, but preserve all
            // actual waves, including CONTROL-styled context cards.
            if ["встряхнуть", "назад к привычному"]
                .iter()
                .any(|action| name.to_lowercase().contains(action))
            {
                return None;
            }
            let station = wave
                .get("seeds")
                .and_then(Value::as_array)
                .and_then(|seeds| wheel_station(seeds.iter().filter_map(Value::as_str)))
                // Older responses omit seeds but expose a real station ID.
                // This is the documented wave.stationId, NOT the card id.
                .or_else(|| {
                    let id = text(wave, "stationId")?;
                    let (kind, tag) = id.split_once(':')?;
                    if kind.is_empty() || tag.is_empty() {
                        return None;
                    }
                    wheel_station([id])
                })?;
            (
                text(item, "id").unwrap_or(&station).to_owned(),
                name,
                text(wave, "description").or(description),
                data.pointer("/agent/cover")
                    .filter(|cover| cover.is_object())
                    .or(data_cover),
                Some(station),
                Vec::new(),
            )
        }
        "ALBUM" => {
            let album = data.get("album")?;
            let artists = data
                .get("artists")
                .or_else(|| album.get("artists"))
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(artist_item)
                .collect();
            (
                entity_id(album)?,
                text(album, "title")
                    .or_else(|| text(data, "title"))
                    .unwrap_or("Альбом"),
                description,
                album
                    .get("cover")
                    .filter(|cover| cover.is_object())
                    .or(data_cover),
                None,
                artists,
            )
        }
        // Some client versions return a standalone artist among the picks.
        "ARTIST" => {
            let artist = data.get("artist")?;
            (
                entity_id(artist)?,
                text(artist, "name")
                    .or_else(|| text(data, "title"))
                    .unwrap_or("Артист"),
                description,
                artist
                    .get("cover")
                    .filter(|cover| cover.is_object())
                    .or(data_cover),
                None,
                Vec::new(),
            )
        }
        _ => return None,
    };
    let cover_url = cover
        .and_then(|cover| text(cover, "uri"))
        .or_else(|| data.pointer("/album/coverUri").and_then(Value::as_str))
        .or_else(|| data.pointer("/artist/ogImage").and_then(Value::as_str));
    Some(WheelItemDto {
        id,
        kind: kind.to_ascii_lowercase(),
        name: name.into(),
        description: description.map(str::to_owned),
        cover_url: img(cover_url, "400x400"),
        color: cover
            .and_then(|cover| text(cover, "color"))
            .or_else(|| text(data, "color"))
            .map(str::to_owned),
        station,
        artists,
        feedback: None,
    })
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value
        .get(key)?
        .as_str()
        .map(str::trim)
        .filter(|text| !text.is_empty())
}

fn entity_id(value: &Value) -> Option<String> {
    let id = value.get("id")?;
    if let Some(number) = id.as_u64().filter(|number| *number > 0) {
        return Some(number.to_string());
    }
    let id = id.as_str()?.trim();
    (!id.is_empty()
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'))
    .then(|| id.to_owned())
}

fn artist_item(value: &Value) -> Option<ArtistDto> {
    Some(ArtistDto {
        id: entity_id(value)?,
        name: text(value, "name")?.into(),
        cover_url: img(
            value
                .pointer("/cover/uri")
                .and_then(Value::as_str)
                .or_else(|| text(value, "ogImage")),
            "200x200",
        ),
    })
}

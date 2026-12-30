use super::*;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

#[derive(Clone)]
pub struct Row {
    pub kind: Kind,
    pub list: String,
    pub(super) old: Item,
    pub title: String,
    pub candidate: Option<TrackDto>,
    pub file: Option<PathBuf>,
    pub selected: bool,
    pub blocked: String,
}
impl Row {
    pub fn caption(&self) -> String {
        format!("{} · {} · {}", self.list, self.title, self.old.id)
    }
    pub fn ready(&self) -> bool {
        self.blocked.is_empty() && (self.candidate.is_some() || self.file.is_some())
    }
}
fn normalized(title: &str) -> String {
    let mut name = title.trim().to_lowercase();
    for suffix in [
        " (clean)",
        " (clean version)",
        " (explicit)",
        " (explicit version)",
        " (без цензуры)",
        " (цензура)",
    ] {
        if let Some(short) = name.strip_suffix(suffix) {
            name = short.to_owned();
            break;
        }
    }
    name
}
fn candidate(old: &TrackDto, v: &Value) -> Option<TrackDto> {
    let title = v["title"].as_str()?.trim().to_lowercase();
    if title.ends_with("(clean)") || title.ends_with("(clean version)") {
        return None;
    }
    let ver = v["version"].as_str().unwrap_or("").trim().to_lowercase();
    if !(v["explicit"] == true
        || v["contentWarning"] == "explicit"
        || title.ends_with("(без цензуры)")
        || title.ends_with("(explicit)")
        || title.ends_with("(explicit version)")
        || ver == "explicit version"
        || ver == "без цензуры"
        || ver == "explicit")
        || !matches!(
            ver.as_str(),
            "" | "explicit" | "explicit version" | "без цензуры" | "original" | "original version"
        )
        || v["available"] != true
        || v["substituted"] == true
    {
        return None;
    }
    let track = map_track(&serde_json::from_value(v.clone()).ok()?);
    if track.id == old.id
        || track.id.is_empty()
        || media::censor_available(&track.id)
        || track.album_id.as_deref().unwrap_or("").is_empty()
        || normalized(&old.title) != normalized(&track.title)
        || old.artists.is_empty()
        || old.artists.iter().any(|a| a.id.is_empty())
        || old
            .artists
            .iter()
            .map(|a| &a.id)
            .ne(track.artists.iter().map(|a| &a.id))
        || old.duration_ms?.abs_diff(track.duration_ms?) > 4000
    {
        return None;
    }
    Some(track)
}
async fn find(api: &Yandex, old: &TrackDto) -> Result<Option<TrackDto>, String> {
    let text = urlencode(&format!("{} {}", artist(old), normalized(&old.title)));
    let mut found = Vec::new();
    for page in 0..3 {
        let result = api
            .get_result(&format!(
                "/search?type=track&nocorrect=true&page={page}&text={text}"
            ))
            .await?;
        let section = &result["tracks"];
        if section.is_null() && result.get("text").is_some() {
            break;
        }
        let results = section["results"]
            .as_array()
            .ok_or("Нет результатов поиска в ответе")?;
        found.extend(results.iter().filter_map(|v| candidate(old, v)));
        let total = section["total"].as_u64().unwrap_or(0);
        if !found.is_empty() || results.is_empty() || total <= (page + 1) * results.len() as u64 {
            break;
        }
    }
    Ok(found.into_iter().min_by_key(|t| {
        t.duration_ms
            .unwrap_or_default()
            .abs_diff(old.duration_ms.unwrap_or_default())
    }))
}
async fn details(api: &Yandex, ids: &[String]) -> Result<HashMap<String, TrackDto>, String> {
    let mut tracks = HashMap::new();
    for batch in ids.chunks(100) {
        let params: Vec<_> = batch.iter().map(|id| ("track-ids", id.clone())).collect();
        let data = api.post_form("/tracks", &params).await?;
        for t in serde_json::from_value::<Vec<YTrack>>(data).map_err(|e| e.to_string())? {
            let t = map_track(&t);
            tracks.insert(t.id.clone(), t);
        }
    }
    Ok(tracks)
}
#[derive(Default)]
pub struct Preview {
    pub rows: Vec<Row>,
    pub errors: Vec<String>,
}
pub async fn scan(
    api: &Yandex,
    uid: i64,
    scope: Option<(i64, String)>,
    p: &Progress,
) -> Result<Preview, String> {
    p.report("Проверяем каталог FckCensor…".into());
    media::refresh_catalog(api, true).await?;
    let mut out = Preview::default();
    let mut lists = Vec::new();
    let mut likes_uuid = None;
    if let Some((kind, name)) = scope {
        lists.push((Some(kind), name))
    } else {
        lists.push((None, "Мне нравится".into()));
        match api.playlists(uid).await {
            Ok(items) => {
                for item in items {
                    if item.kind > 0
                        && item.owner_uid.unwrap_or(uid) == uid
                        && !lists.iter().any(|(k, _)| *k == Some(item.kind))
                    {
                        lists.push((Some(item.kind), item.title))
                    }
                }
            }
            Err(e) => out.errors.push(e),
        }
    }
    let mut cache = HashMap::new();
    for (n, (kind, name)) in lists.iter().enumerate() {
        if p.stopped() {
            return Err("Поиск остановлен".into());
        }
        p.report(format!("Список {} из {} · {name}", n + 1, lists.len()));
        let store = Remote {
            api,
            uid,
            kind: *kind,
        };
        let s = match store.read().await {
            Ok(v) => v,
            Err(e) => {
                out.errors.push(format!("{name} · {e}"));
                continue;
            }
        };
        if kind.is_none() {
            likes_uuid = s.uuid.clone()
        } else if likes_uuid.is_some() && likes_uuid == s.uuid {
            continue;
        }
        let mut seen = HashSet::new();
        let ids: Vec<_> = s
            .items
            .iter()
            .filter(|t| media::censor_available(&t.id) && seen.insert(t.id.clone()))
            .map(|t| t.id.clone())
            .collect();
        let tracks = match details(api, &ids).await {
            Ok(v) => v,
            Err(e) => {
                out.errors.push(format!("{name} · {e}"));
                continue;
            }
        };
        let mut targets = HashSet::new();
        for (i, id) in ids.iter().enumerate() {
            if p.stopped() {
                return Err("Поиск остановлен".into());
            }
            let Some(t) = tracks.get(id) else {
                out.errors.push(format!("{name} · нет данных о треке {id}"));
                continue;
            };
            let title = format!("{} — {}", artist(t), t.title);
            p.report(format!("{name} · {} из {} · {title}", i + 1, ids.len()));
            if !cache.contains_key(id) {
                cache.insert(id.clone(), find(api, t).await);
            }
            let mut blocked = String::new();
            let candidate = match &cache[id] {
                Ok(v) => v.clone(),
                Err(e) => {
                    blocked = e.clone();
                    None
                }
            };
            if s.position(id).is_err() {
                blocked = "Исходный трек повторяется".into()
            }
            if let Some(new) = &candidate {
                if s.items.iter().any(|item| item.id == new.id) || !targets.insert(new.id.clone()) {
                    blocked = "Замена уже есть в списке".into();
                }
            }
            out.rows.push(Row {
                kind: *kind,
                list: name.clone(),
                old: Item {
                    id: id.clone(),
                    album: t.album_id.clone().unwrap_or_default(),
                },
                title,
                candidate,
                file: None,
                selected: false,
                blocked,
            });
        }
    }
    Ok(out)
}

#[test]
fn explicit_match_requires_artist_title_duration_and_distinct_id() {
    use serde_json::json;
    let mut raw = json!({"id":13,"title":"Свет","artists":[{"id":18}],"albums":[{"id":95}],"available":true,"durationMs":94000,"contentWarning":"explicit"});
    let mut old = map_track(&serde_json::from_value(raw.clone()).unwrap());
    assert!(candidate(&old, &raw).is_none());
    old.id = "12".into();
    old.title = "Свет (Clean)".into();
    assert_eq!(candidate(&old, &raw).unwrap().id, "13");
    for (field, val) in [
        ("available", json!(false)),
        ("artists", json!([{"id":19}])),
        ("durationMs", json!(151000)),
        ("contentWarning", json!(null)),
        ("version", json!("Remix")),
        ("title", json!("Тень")),
    ] {
        let saved = raw[field].take();
        raw[field] = val;
        assert!(candidate(&old, &raw).is_none(), "{field}");
        raw[field] = saved;
    }
}

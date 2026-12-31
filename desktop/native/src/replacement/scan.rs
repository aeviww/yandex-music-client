use super::*;
use std::collections::{HashMap, HashSet};

#[derive(Clone)]
pub struct Row {
    pub kind: Kind,
    pub list: String,
    pub(super) old: Item,
    pub title: String,
    pub(super) name: String,
    pub(super) artist: String,
    /// Chosen by hand instead of the FckCensor recording.
    pub file: Option<PathBuf>,
    pub selected: bool,
    pub blocked: String,
}
impl Row {
    pub fn caption(&self) -> String {
        format!("{} · {}", self.list, self.title)
    }
    pub fn ready(&self) -> bool {
        self.blocked.is_empty()
    }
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
        for id in &ids {
            if p.stopped() {
                return Err("Поиск остановлен".into());
            }
            let Some(t) = tracks.get(id) else {
                out.errors.push(format!("{name} · нет данных о треке {id}"));
                continue;
            };
            let title = format!("{} — {}", artist(t), t.title);
            let blocked = if s.position(id).is_err() {
                "Трек встречается в списке несколько раз. Убери повтор".into()
            } else {
                String::new()
            };
            out.rows.push(Row {
                kind: *kind,
                list: name.clone(),
                old: Item {
                    id: id.clone(),
                    album: t.album_id.clone().unwrap_or_default(),
                },
                title,
                name: t.title.clone(),
                artist: artist(t),
                file: None,
                selected: blocked.is_empty(),
                blocked,
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
impl Row {
    pub(super) fn sample(id: &str) -> Self {
        Self {
            kind: None,
            list: "Мне нравится".into(),
            old: Item { id: id.into(), album: String::new() },
            title: "Исполнитель — Трек".into(),
            name: "Трек".into(),
            artist: "Исполнитель".into(),
            file: None,
            selected: true,
            blocked: String::new(),
        }
    }
}

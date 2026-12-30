//! Server-side replacements. FckCensorData is an index only, never an audio source.
use crate::{media, music::artist, prefs_path, yandex::*};
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};
mod api;
mod scan;
use api::Remote;
pub use scan::{scan, Preview, Row};

pub type Kind = Option<i64>; // None = likes
const CONFLICT: &str = "Список изменился. Проверь треки и повтори поиск";
#[derive(Clone, Serialize, Deserialize, Debug)]
struct Item {
    id: String,
    album: String,
}
struct Snapshot {
    items: Vec<Item>,
    revision: i64,
    uuid: Option<String>,
}
impl Snapshot {
    fn position(&self, id: &str) -> Result<Option<usize>, String> {
        let mut matches = self.items.iter().enumerate().filter(|(_, t)| t.id == id);
        let first = matches.next().map(|(i, _)| i);
        if matches.next().is_some() {
            return Err("В списке несколько одинаковых ID".into());
        }
        Ok(first)
    }
    fn fingerprint(&self, kind: Kind, exclude: &str) -> String {
        use sha2::{Digest, Sha256};
        let mut ids: Vec<_> = self
            .items
            .iter()
            .map(|t| t.id.as_str())
            .filter(|id| *id != exclude)
            .collect();
        if kind.is_none() {
            ids.sort_unstable()
        }
        hex::encode(Sha256::digest(serde_json::to_vec(&ids).unwrap()))
    }
}

enum Edit {
    Add(usize, Item),
    Remove(usize, Item),
    Move(usize, usize, Item),
}
trait Store {
    async fn read(&self) -> Result<Snapshot, String>;
    async fn write(&self, revision: i64, op: Edit) -> Result<(), String>;
}
#[derive(Default, Clone)]
pub struct Progress {
    pub stop: Arc<AtomicBool>,
    pub text: Arc<Mutex<String>>,
}
impl Progress {
    fn report(&self, msg: String) {
        *self.text.lock().unwrap() = msg
    }
    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct Change {
    kind: Kind,
    title: String,
    old: Item,
    new: String,
    at: usize,
    rest: String,
}
impl Change {
    fn plan(
        kind: Kind,
        title: String,
        s: &Snapshot,
        old: &Item,
        new: &str,
    ) -> Result<Self, String> {
        let at = s.position(&old.id)?.ok_or(CONFLICT)?;
        if new.is_empty() || s.position(new)?.is_some() {
            return Err("Замена уже есть в списке".into());
        }
        let mut old = old.clone();
        if !s.items[at].album.is_empty() {
            old.album = s.items[at].album.clone()
        }
        if kind.is_some() && old.album.is_empty() {
            return Err("Нет ID альбома для отмены".into());
        }
        Ok(Self {
            kind,
            title,
            old: old.clone(),
            new: new.into(),
            at,
            rest: s.fingerprint(kind, &old.id),
        })
    }
    // A write is never retried at a stale offset. Ignore only the pair being edited.
    fn check(&self, s: &Snapshot) -> Result<(Option<usize>, Option<usize>), String> {
        let old = s.position(&self.old.id)?;
        let new = s.position(&self.new)?;
        let mut rest = Snapshot {
            items: s.items.clone(),
            revision: 0,
            uuid: None,
        };
        if let Some(i) = new {
            rest.items.remove(i);
        }
        if rest.fingerprint(self.kind, &self.old.id) != self.rest
            || (self.kind.is_some()
                && old.is_some()
                && rest.position(&self.old.id)? != Some(self.at))
        {
            return Err(CONFLICT.into());
        }
        Ok((old, new))
    }
    async fn finish(&self, store: &impl Store, mut s: Snapshot) -> Result<(), String> {
        let (old, new) = self.check(&s)?;
        let mut i = old.ok_or(CONFLICT)?;
        let j = new.ok_or("Добавление не подтверждено. Исходный трек сохранён")?;
        if self.kind.is_some() && j != self.at {
            store
                .write(s.revision, Edit::Move(j, self.at, s.items[j].clone()))
                .await?;
            s = store.read().await?;
            let (old, new) = self.check(&s)?;
            if new != Some(self.at) {
                return Err("Не подтверждена позиция замены".into());
            }
            i = old.ok_or(CONFLICT)?;
        }
        store
            .write(s.revision, Edit::Remove(i, self.old.clone()))
            .await?;
        let after = store.read().await?;
        let (old, new) = self.check(&after)?;
        if old.is_some() || new.is_none() || (self.kind.is_some() && new != Some(self.at)) {
            return Err("Замена не подтверждена".into());
        }
        Ok(())
    }
    async fn restore(&self, store: &impl Store) -> Result<(), String> {
        let mut s = store.read().await?;
        let (old, new) = self.check(&s)?;
        if old.is_none() {
            if new.is_none() || (self.kind.is_some() && new != Some(self.at)) {
                return Err(CONFLICT.into());
            }
            store
                .write(s.revision, Edit::Add(self.at, self.old.clone()))
                .await?;
            s = store.read().await?;
        }
        let (old, new) = self.check(&s)?;
        if old.is_none() {
            return Err("Не удалось восстановить исходный трек".into());
        }
        if let Some(j) = new {
            store
                .write(s.revision, Edit::Remove(j, s.items[j].clone()))
                .await?;
            let after = store.read().await?;
            let (old, new) = self.check(&after)?;
            if old.is_none() || new.is_some() {
                return Err("Отмена не подтверждена".into());
            }
        }
        Ok(())
    }
}

// Save the inverse before sending the first write, including for interrupted uploads.
#[derive(Default, Serialize, Deserialize)]
pub struct History(Vec<Vec<Change>>);
impl History {
    fn path(uid: i64) -> Result<PathBuf, String> {
        Ok(prefs_path()
            .ok_or("Нет папки настроек")?
            .with_file_name(format!("replacements-{uid}.json")))
    }
    pub fn load(uid: i64) -> Result<Self, String> {
        match std::fs::read(Self::path(uid)?) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| format!("Журнал замен · {e}")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.to_string()),
        }
    }
    fn save(&self, uid: i64) -> Result<(), String> {
        let path = Self::path(uid)?;
        let dir = path.parent().unwrap();
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
        serde_json::to_writer(&mut file, self).map_err(|e| e.to_string())?;
        file.as_file().sync_all().map_err(|e| e.to_string())?;
        file.persist(path).map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn last(&self) -> Vec<String> {
        self.0
            .last()
            .into_iter()
            .flatten()
            .map(|c| c.title.clone())
            .collect()
    }
}
pub async fn undo(api: &Yandex, uid: i64, p: &Progress) -> Result<String, String> {
    let mut history = History::load(uid)?;
    let total = history.last().len();
    for i in 0..total {
        if p.stopped() {
            return Ok(format!("Отмена остановлена · {i} из {total}"));
        }
        let change = history.0.last().unwrap().last().unwrap();
        p.report(format!(
            "Возвращаем · {} из {total} · {}",
            i + 1,
            change.title
        ));
        change
            .restore(&Remote {
                api,
                uid,
                kind: change.kind,
            })
            .await
            .map_err(|e| format!("{} · {e}", change.title))?;
        let batch = history.0.last_mut().unwrap();
        batch.pop();
        if batch.is_empty() {
            history.0.pop();
        }
        history.save(uid)?;
    }
    Ok(format!("Отменено · {total}"))
}
async fn replace(
    store: &Remote<'_>,
    row: &Row,
    history: &mut History,
    p: &Progress,
) -> Result<(), String> {
    let s = store.read().await?;
    if s.position(&row.old.id)?.is_none() {
        return Err(CONFLICT.into());
    }
    let mut upload = None;
    let new = if let Some(t) = &row.candidate {
        Item {
            id: t.id.clone(),
            album: t.album_id.clone().ok_or("Нет альбома")?,
        }
    } else {
        let file = row.file.as_ref().ok_or("Выбери файл")?;
        let u = store.prepare(&s, file).await?;
        let id = u.id.clone();
        upload = Some(u);
        Item {
            id,
            album: String::new(),
        }
    };
    let change = Change::plan(row.kind, row.caption(), &s, &row.old, &new.id)?;
    if upload.is_none() && !store.ready(&new.id).await? {
        return Err("Замена недоступна для воспроизведения".into());
    }
    if p.stopped() {
        return Err("Остановлено".into());
    }
    history.0.last_mut().unwrap().push(change.clone());
    history.save(store.uid)?;
    let added = if let Some(file) = upload {
        p.report(format!("Загрузка · {}", row.caption()));
        file.send().await?;
        let mut tries = 0;
        p.report(format!("Обработка файла · {}", row.caption()));
        loop {
            tokio::time::sleep(Duration::from_secs(2)).await;
            let state = store.read().await?;
            if change.check(&state)?.1.is_some() && store.ready(&change.new).await? {
                break state;
            }
            tries += 1;
            if tries >= 30 {
                return Err("Яндекс ещё не подтвердил файл. Исходный трек сохранён".into());
            }
        }
    } else {
        store.write(s.revision, Edit::Add(change.at, new)).await?;
        store.read().await?
    };
    change.finish(store, added).await
}
pub async fn apply(api: &Yandex, uid: i64, rows: Vec<Row>, p: &Progress) -> Result<String, String> {
    let mut history = History::load(uid)?;
    let mut files = std::collections::HashSet::new();
    for row in &rows {
        if let Some(path) = &row.file {
            if !files.insert((row.kind, path.canonicalize().map_err(|e| e.to_string())?)) {
                return Err("Один файл выбран несколько раз для одного списка".into());
            }
        }
    }
    history.0.push(Vec::new());
    let total = rows.len();
    for (i, row) in rows.iter().enumerate() {
        if p.stopped() {
            return Ok(format!("Остановлено · заменено {i} из {total}"));
        }
        p.report(format!("Замена · {} из {total} · {}", i + 1, row.caption()));
        let store = Remote {
            api,
            uid,
            kind: row.kind,
        };
        if let Err(e) = replace(&store, row, &mut history, p).await {
            return Err(format!("Заменено {i} из {total} · {} · {e}", row.caption()));
        }
    }
    Ok(format!("Заменено · {total}"))
}
#[cfg(test)]
mod tests;

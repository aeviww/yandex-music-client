use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

#[derive(Default)]
struct StatsInner {
    dir: Option<PathBuf>,
    tracks: HashMap<String, StatsTrackMeta>,
    tracks_loaded: bool,
    warning: Option<String>,
}

#[derive(Clone, Default)]
pub struct StatsState(Arc<Mutex<StatsInner>>);

fn lock_state(state: &StatsState) -> MutexGuard<'_, StatsInner> {
    state.0.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatsArtistMeta {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatsTrackMeta {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub artists: Vec<StatsArtistMeta>,
    #[serde(default)]
    pub album_id: Option<String>,
    #[serde(default)]
    pub album_title: Option<String>,
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(default)]
    pub duration_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayEventV2 {
    pub sid: String,
    pub tid: String,
    pub at: i64,
    pub end: i64,
    pub sec: f64,
    #[serde(default)]
    pub dur: Option<u64>,
    #[serde(default)]
    pub src: String,
    #[serde(default)]
    pub fin: bool,
    #[serde(default)]
    pub days: HashMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatsSnapshot {
    pub version: u32,
    pub events: Vec<PlayEventV2>,
    pub tracks: HashMap<String, StatsTrackMeta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StatsExport {
    version: u32,
    exported_at: i64,
    events: Vec<PlayEventV2>,
    tracks: HashMap<String, StatsTrackMeta>,
}

fn now_unix_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn stats_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("stats");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn tracks_path(dir: &Path) -> PathBuf {
    dir.join("tracks-v1.json")
}

fn valid_month(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() == 7
        && bytes[4] == b'-'
        && bytes[..4].iter().all(|b| b.is_ascii_digit())
        && bytes[5..].iter().all(|b| b.is_ascii_digit())
}

fn month_for_event(event: &PlayEventV2) -> String {
    if let Some(day) = event.days.keys().min() {
        if day.len() >= 7 && valid_month(&day[..7]) {
            return day[..7].to_string();
        }
    }
    "misc".to_string()
}

fn event_file_path(dir: &Path, month: &str) -> PathBuf {
    dir.join(format!("events-{month}.jsonl"))
}

fn should_replace_event(prev: &PlayEventV2, next: &PlayEventV2) -> bool {
    if next.fin != prev.fin {
        return next.fin;
    }
    if next.sec != prev.sec {
        return next.sec > prev.sec;
    }
    next.end >= prev.end
}

fn atomic_write(path: &Path, content: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "missing parent directory".to_string())?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    tmp.write_all(content).map_err(|e| e.to_string())?;
    tmp.flush().map_err(|e| e.to_string())?;
    tmp.as_file().sync_all().map_err(|e| e.to_string())?;
    tmp.persist(path).map_err(|e| e.error.to_string())?;
    Ok(())
}

fn read_tracks(dir: &Path) -> Result<(HashMap<String, StatsTrackMeta>, Option<String>), String> {
    let path = tracks_path(dir);
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Ok((HashMap::new(), None));
        }
        Err(e) => {
            return Err(format!("Не удалось прочитать tracks-v1.json: {e}"));
        }
    };

    match serde_json::from_slice::<HashMap<String, StatsTrackMeta>>(&bytes) {
        Ok(tracks) => Ok((tracks, None)),
        Err(parse_err) => {
            let stamp = now_unix_ms();
            let mut backup_name = format!("tracks-v1.corrupt-{stamp}.json");
            let mut backup_path = dir.join(&backup_name);
            let mut suffix = 1u32;
            while backup_path.exists() {
                backup_name = format!("tracks-v1.corrupt-{stamp}-{suffix}.json");
                backup_path = dir.join(&backup_name);
                suffix += 1;
            }
            fs::rename(&path, &backup_path).map_err(|e| {
                format!(
                    "Файл метаданных повреждён ({parse_err}), и не удалось перенести его в {backup_name}: {e}"
                )
            })?;
            Ok((
                HashMap::new(),
                Some(format!(
                    "Файл метаданных треков был повреждён и сохранён как {backup_name}"
                )),
            ))
        }
    }
}

fn ensure_tracks_loaded(inner: &mut StatsInner, dir: &Path) -> Result<(), String> {
    if inner.tracks_loaded && inner.dir.as_deref() == Some(dir) {
        return Ok(());
    }
    let (tracks, warning) = read_tracks(dir)?;
    inner.dir = Some(dir.to_path_buf());
    inner.tracks = tracks;
    inner.tracks_loaded = true;
    inner.warning = warning;
    Ok(())
}

fn write_tracks(dir: &Path, tracks: &HashMap<String, StatsTrackMeta>) -> Result<(), String> {
    let bytes = serde_json::to_vec(tracks).map_err(|e| e.to_string())?;
    atomic_write(&tracks_path(dir), &bytes)
}

fn read_events_from_dir(dir: &Path) -> Vec<PlayEventV2> {
    let mut by_sid: HashMap<String, PlayEventV2> = HashMap::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|v| v.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with("events-") && n.ends_with(".jsonl"))
                .unwrap_or(false)
        })
        .collect();
    files.sort();

    for file in files {
        let Ok(raw) = fs::read_to_string(&file) else {
            continue;
        };
        let mut total_lines = 0usize;
        let mut file_map: HashMap<String, PlayEventV2> = HashMap::new();
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Ok(ev) = serde_json::from_str::<PlayEventV2>(trimmed) {
                total_lines += 1;
                let replace = file_map
                    .get(&ev.sid)
                    .map(|prev| should_replace_event(prev, &ev))
                    .unwrap_or(true);
                if replace {
                    file_map.insert(ev.sid.clone(), ev);
                }
            }
        }
        // Compact file lazily if checkpoint lines caused noticeable duplication.
        if total_lines > file_map.len() + 200 && total_lines * 4 > file_map.len() * 5 {
            let mut list: Vec<&PlayEventV2> = file_map.values().collect();
            list.sort_by_key(|e| (e.at, e.sid.clone()));
            let mut buf = String::new();
            for ev in list {
                if let Ok(line) = serde_json::to_string(ev) {
                    buf.push_str(&line);
                    buf.push('\n');
                }
            }
            let _ = atomic_write(&file, buf.as_bytes());
        }
        for (sid, ev) in file_map {
            let replace = by_sid
                .get(&sid)
                .map(|prev| should_replace_event(prev, &ev))
                .unwrap_or(true);
            if replace {
                by_sid.insert(sid, ev);
            }
        }
    }

    let mut events: Vec<PlayEventV2> = by_sid.into_values().collect();
    events.sort_by_key(|e| (e.at, e.sid.clone()));
    events
}

fn write_events_by_month(dir: &Path, events: &[PlayEventV2]) -> Result<(), String> {
    let mut groups: HashMap<String, Vec<&PlayEventV2>> = HashMap::new();
    for ev in events {
        groups.entry(month_for_event(ev)).or_default().push(ev);
    }
    for (month, mut list) in groups {
        list.sort_by_key(|e| (e.at, e.sid.clone()));
        let mut buf = String::new();
        for ev in list {
            let line = serde_json::to_string(ev).map_err(|e| e.to_string())?;
            buf.push_str(&line);
            buf.push('\n');
        }
        atomic_write(&event_file_path(dir, &month), buf.as_bytes())?;
    }
    Ok(())
}

fn merge_track_meta(existing: Option<&StatsTrackMeta>, incoming: &StatsTrackMeta) -> StatsTrackMeta {
    match existing {
        None => incoming.clone(),
        Some(prev) => StatsTrackMeta {
            id: incoming.id.clone(),
            title: if incoming.title.is_empty() {
                prev.title.clone()
            } else {
                incoming.title.clone()
            },
            artists: if incoming.artists.is_empty() {
                prev.artists.clone()
            } else if prev.artists.len() > incoming.artists.len()
                && incoming.artists.iter().all(|a| a.id.is_empty())
            {
                prev.artists.clone()
            } else {
                incoming.artists.clone()
            },
            album_id: incoming.album_id.clone().or_else(|| prev.album_id.clone()),
            album_title: incoming
                .album_title
                .clone()
                .or_else(|| prev.album_title.clone()),
            cover: incoming.cover.clone().or_else(|| prev.cover.clone()),
            duration_ms: incoming.duration_ms.or(prev.duration_ms),
        },
    }
}

fn clear_stats_files(dir: &Path) -> Result<(), String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if (name.starts_with("events-") && name.ends_with(".jsonl"))
                || name == "tracks-v1.json"
            {
                let _ = fs::remove_file(path);
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn stats_load(
    app: AppHandle,
    state: tauri::State<'_, StatsState>,
) -> Result<StatsSnapshot, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut inner = lock_state(&state);
        let dir = stats_dir(&app)?;
        let events = read_events_from_dir(&dir);
        let (tracks, warning) = read_tracks(&dir)?;
        inner.dir = Some(dir);
        inner.tracks = tracks.clone();
        inner.tracks_loaded = true;
        inner.warning = warning.clone();
        Ok(StatsSnapshot {
            version: 2,
            events,
            tracks,
            warning,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn stats_upsert_event(
    app: AppHandle,
    state: tauri::State<'_, StatsState>,
    event: PlayEventV2,
    track: StatsTrackMeta,
) -> Result<(), String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut inner = lock_state(&state);
        let dir = stats_dir(&app)?;
        let month = month_for_event(&event);
        let path = event_file_path(&dir, &month);
        let line = serde_json::to_string(&event).map_err(|e| e.to_string())?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| e.to_string())?;
        writeln!(file, "{line}").map_err(|e| e.to_string())?;

        ensure_tracks_loaded(&mut inner, &dir)?;
        let merged = merge_track_meta(inner.tracks.get(&track.id), &track);
        if inner.tracks.get(&track.id) != Some(&merged) {
            let mut next_tracks = inner.tracks.clone();
            next_tracks.insert(track.id.clone(), merged);
            write_tracks(&dir, &next_tracks)?;
            inner.tracks = next_tracks;
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn stats_import_batch(
    app: AppHandle,
    state: tauri::State<'_, StatsState>,
    events: Vec<PlayEventV2>,
    tracks: HashMap<String, StatsTrackMeta>,
    replace: bool,
) -> Result<StatsSnapshot, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut inner = lock_state(&state);
        let dir = stats_dir(&app)?;
        let mut merged_events: HashMap<String, PlayEventV2> = HashMap::new();
        let mut warning = None;
        let mut merged_tracks: HashMap<String, StatsTrackMeta> = if replace {
            clear_stats_files(&dir)?;
            HashMap::new()
        } else {
            for ev in read_events_from_dir(&dir) {
                merged_events.insert(ev.sid.clone(), ev);
            }
            ensure_tracks_loaded(&mut inner, &dir)?;
            warning = inner.warning.clone();
            inner.tracks.clone()
        };

        for ev in events {
            if ev.sid.is_empty() || ev.tid.is_empty() {
                continue;
            }
            let replace_entry = merged_events
                .get(&ev.sid)
                .map(|prev| should_replace_event(prev, &ev))
                .unwrap_or(true);
            if replace_entry {
                merged_events.insert(ev.sid.clone(), ev);
            }
        }

        for (id, meta) in tracks {
            let merged = merge_track_meta(merged_tracks.get(&id), &meta);
            merged_tracks.insert(id, merged);
        }

        let mut final_events: Vec<PlayEventV2> = merged_events.into_values().collect();
        final_events.sort_by_key(|e| (e.at, e.sid.clone()));

        write_events_by_month(&dir, &final_events)?;
        write_tracks(&dir, &merged_tracks)?;

        inner.dir = Some(dir);
        inner.tracks = merged_tracks.clone();
        inner.tracks_loaded = true;
        inner.warning = warning.clone();

        Ok(StatsSnapshot {
            version: 2,
            events: final_events,
            tracks: merged_tracks,
            warning,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn stats_export_json(
    app: AppHandle,
    state: tauri::State<'_, StatsState>,
) -> Result<String, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut inner = lock_state(&state);
        let dir = stats_dir(&app)?;
        let events = read_events_from_dir(&dir);
        ensure_tracks_loaded(&mut inner, &dir)?;
        let exported_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        let payload = StatsExport {
            version: 2,
            exported_at,
            events,
            tracks: inner.tracks.clone(),
        };
        serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn stats_clear(
    app: AppHandle,
    state: tauri::State<'_, StatsState>,
) -> Result<(), String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut inner = lock_state(&state);
        let dir = stats_dir(&app)?;
        clear_stats_files(&dir)?;
        inner.dir = Some(dir);
        inner.tracks.clear();
        inner.tracks_loaded = true;
        inner.warning = None;
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_event(sid: &str, at: i64, end: i64, sec: f64, fin: bool) -> PlayEventV2 {
        let mut days = HashMap::new();
        days.insert("2026-12-28".to_string(), sec);
        PlayEventV2 {
            sid: sid.to_string(),
            tid: "t1".to_string(),
            at,
            end,
            sec,
            dur: Some(180_000),
            src: "yandex".to_string(),
            fin,
            days,
        }
    }

    #[test]
    fn atomic_write_creates_and_replaces_without_leftovers() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("tracks-v1.json");

        atomic_write(&target, br#"{"a":1}"#).unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), r#"{"a":1}"#);

        atomic_write(&target, br#"{"b":2}"#).unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), r#"{"b":2}"#);

        let entries: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .collect();
        assert_eq!(entries.len(), 1);
    }

    #[test]
    fn read_tracks_handles_missing_valid_and_quarantines_corrupt() {
        let dir = tempfile::tempdir().unwrap();

        let (empty, warn) = read_tracks(dir.path()).unwrap();
        assert!(empty.is_empty());
        assert!(warn.is_none());

        let path = tracks_path(dir.path());
        fs::write(&path, "{not valid json").unwrap();
        let (tracks, warn) = read_tracks(dir.path()).unwrap();
        assert!(tracks.is_empty());
        assert!(warn.is_some());
        assert!(!path.exists());

        let has_backup = fs::read_dir(dir.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("tracks-v1.corrupt-")
            });
        assert!(has_backup);

        let mut map = HashMap::new();
        map.insert(
            "t1".to_string(),
            StatsTrackMeta {
                id: "t1".to_string(),
                title: "Song".to_string(),
                artists: vec![StatsArtistMeta {
                    id: "a1".to_string(),
                    name: "Artist".to_string(),
                }],
                album_id: None,
                album_title: None,
                cover: None,
                duration_ms: Some(120_000),
            },
        );
        write_tracks(dir.path(), &map).unwrap();
        let (loaded, warn2) = read_tracks(dir.path()).unwrap();
        assert!(warn2.is_none());
        assert_eq!(loaded, map);
    }

    #[test]
    fn read_events_prefers_finished_and_longer_over_stale_later_lines() {
        let dir = tempfile::tempdir().unwrap();
        let path = event_file_path(dir.path(), "2026-12");

        let finished = mk_event("s1", 1000, 5000, 120.0, true);
        let stale_unfinished = mk_event("s1", 1000, 6000, 150.0, false);
        let short = mk_event("s2", 2000, 3000, 30.0, false);
        let longer = mk_event("s2", 2000, 4000, 60.0, false);
        let stale_short = mk_event("s2", 2000, 5000, 15.0, false);

        let content = [finished, stale_unfinished, short, longer, stale_short]
            .iter()
            .map(|e| serde_json::to_string(e).unwrap())
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(&path, content).unwrap();

        let events = read_events_from_dir(dir.path());
        assert_eq!(events.len(), 2);
        assert!(events[0].fin);
        assert_eq!(events[0].sec, 120.0);
        assert!(!events[1].fin);
        assert_eq!(events[1].sec, 60.0);
    }

    #[test]
    fn merge_track_meta_preserves_richer_artists() {
        let prev = StatsTrackMeta {
            id: "t1".to_string(),
            title: "Collab".to_string(),
            artists: vec![
                StatsArtistMeta {
                    id: "a1".to_string(),
                    name: "Alpha".to_string(),
                },
                StatsArtistMeta {
                    id: "a2".to_string(),
                    name: "Beta".to_string(),
                },
            ],
            album_id: Some("al1".to_string()),
            album_title: Some("Album".to_string()),
            cover: Some("https://example/c.jpg".to_string()),
            duration_ms: Some(180_000),
        };
        let incoming = StatsTrackMeta {
            id: "t1".to_string(),
            title: "".to_string(),
            artists: vec![StatsArtistMeta {
                id: "".to_string(),
                name: "Alpha".to_string(),
            }],
            album_id: None,
            album_title: None,
            cover: None,
            duration_ms: None,
        };
        let merged = merge_track_meta(Some(&prev), &incoming);
        assert_eq!(merged, prev);
    }
}

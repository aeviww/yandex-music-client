use lofty::prelude::{Accessor, AudioFile, TaggedFileExt};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
use tauri::{AppHandle, Manager};

#[derive(Serialize, Deserialize, Clone)]
struct Artist {
    id: String,
    name: String,
}

#[derive(Serialize, Deserialize, Clone)]
struct Song {
    id: String,
    title: String,
    artists: Vec<Artist>,
    album_title: Option<String>,
    duration_ms: Option<u64>,
    available: bool,
}

#[derive(Serialize, Deserialize, Clone)]
struct File {
    path: PathBuf,
    stamp: (u64, u128),
    song: Song,
}

#[derive(Default, Serialize, Deserialize)]
struct Index {
    folders: Vec<PathBuf>,
    files: BTreeMap<String, File>,
}

static SCAN: Mutex<()> = Mutex::new(());
static INDEX: Mutex<Option<Arc<Index>>> = Mutex::new(None);

#[derive(Serialize)]
pub struct Library {
    folders: Vec<PathBuf>,
    tracks: Vec<Song>,
    skipped: usize,
}

pub(super) fn index_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("music-index-v1.json"))
}

fn read_index(app: &AppHandle) -> Result<Index, String> {
    let path = index_path(app)?;
    if !path.exists() {
        return Ok(Index::default());
    }
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}

fn audio(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|v| v.to_str())
        .unwrap_or_default();
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "mp3" | "flac" | "ogg" | "opus" | "wav" | "m4a" | "aac" | "mp4" | "aiff"
    )
}

fn inspect(path: &Path, old: &Index) -> Option<File> {
    let meta = path.metadata().ok()?;
    let stamp = (
        meta.len(),
        meta.modified()
            .ok()?
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_nanos(),
    );
    let id = format!(
        "local:{:x}",
        Sha256::digest(path.to_string_lossy().as_bytes())
    );
    if let Some(item) = old.files.get(&id).filter(|item| item.stamp == stamp) {
        return Some(item.clone());
    }
    let media = lofty::read_from_path(path).ok();
    let tag = media
        .as_ref()
        .and_then(|f| f.primary_tag().or_else(|| f.first_tag()));
    let title = tag
        .and_then(|t| t.title())
        .map(|s| s.into_owned())
        .unwrap_or_else(|| {
            path.file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        });
    let artists = tag
        .and_then(|t| t.artist())
        .map(|name| Artist {
            id: String::new(),
            name: name.into_owned(),
        })
        .into_iter()
        .collect();
    let song = Song {
        id,
        title,
        artists,
        available: true,
        album_title: tag.and_then(|t| t.album()).map(|s| s.into_owned()),
        duration_ms: media.map(|f| f.properties().duration().as_millis() as u64),
    };
    Some(File {
        path: path.into(),
        stamp,
        song,
    })
}

fn scan(folders: Vec<PathBuf>, old: &Index) -> (Index, usize) {
    let mut files = BTreeMap::new();
    let mut skipped = 0;
    for root in &folders {
        for entry in walkdir::WalkDir::new(root).follow_links(false) {
            let Ok(entry) = entry else {
                skipped += 1;
                continue;
            };
            if !entry.file_type().is_file() || !audio(entry.path()) {
                continue;
            }
            if let Some(file) = inspect(entry.path(), old) {
                files.insert(file.song.id.clone(), file);
            } else {
                skipped += 1;
            }
        }
    }
    (Index { folders, files }, skipped)
}

#[tauri::command]
pub async fn local_library(
    app: AppHandle,
    action: String,
    remove: Option<String>,
) -> Result<Library, String> {
    let picked = if action == "add" {
        rfd::AsyncFileDialog::new()
            .set_title("Папка с музыкой")
            .pick_folder()
            .await
            .map(|p| p.path().to_owned())
    } else {
        None
    };
    tauri::async_runtime::spawn_blocking(move || {
        let _scan = SCAN.lock().map_err(|_| "Сканирование недоступно")?;
        let mut guard = INDEX.lock().map_err(|_| "Индекс недоступен")?;
        if guard.is_none() {
            *guard = Some(Arc::new(read_index(&app)?));
        }
        let mut index = guard.as_ref().unwrap().clone();
        drop(guard);
        let mut folders = index.folders.clone();
        let mut skipped = 0;
        if let Some(folder) = picked {
            if !folders.contains(&folder) {
                folders.push(folder);
            }
        }
        if let Some(path) = remove {
            folders.retain(|p| p != Path::new(&path));
        }
        if folders != index.folders || action == "scan" {
            let (new, errors) = scan(folders, &index);
            skipped = errors;
            let file = index_path(&app)?;
            let tmp = file.with_extension("tmp");
            fs::write(&tmp, serde_json::to_vec(&new).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
            fs::rename(tmp, file).map_err(|e| e.to_string())?;
            index = Arc::new(new);
            *INDEX.lock().map_err(|_| "Индекс недоступен")? = Some(index.clone());
        }
        let mut tracks: Vec<_> = index.files.values().map(|f| f.song.clone()).collect();
        tracks.sort_by_cached_key(|t| t.title.to_lowercase());
        Ok(Library {
            folders: index.folders.clone(),
            tracks,
            skipped,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn local_audio(app: AppHandle, id: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut guard = INDEX.lock().map_err(|_| "Индекс недоступен")?;
        if guard.is_none() {
            *guard = Some(Arc::new(read_index(&app)?));
        }
        let file = guard
            .as_ref()
            .and_then(|i| i.files.get(&id))
            .ok_or("Обнови локальную медиатеку")?;
        if !audio(&file.path) || !file.path.is_file() {
            return Err("Файл недоступен".into());
        }
        Ok(file.path.to_string_lossy().into_owned())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[test]
fn nested_library_roundtrip_and_removal() {
    let dir = std::env::temp_dir().join(format!(
        "mashiro-index-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let nested = dir.join("album");
    fs::create_dir(&nested).unwrap();
    let path = nested.join("track.MP3");
    fs::write(&path, b"missing tags").unwrap();
    fs::write(nested.join("skip.txt"), b"").unwrap();
    let (index, errors) = scan(vec![dir.clone(), nested.clone()], &Index::default());
    assert_eq!(errors, 0);
    assert_eq!(index.files.len(), 1);
    let restored: Index = serde_json::from_slice(&serde_json::to_vec(&index).unwrap()).unwrap();
    let song = &restored.files.values().next().unwrap().song;
    assert_eq!(song.title, "track");
    assert!(song.id.starts_with("local:"));
    fs::remove_file(path).unwrap();
    assert!(scan(vec![dir.clone()], &restored).0.files.is_empty());
    fs::remove_file(nested.join("skip.txt")).unwrap();
    fs::remove_dir(nested).unwrap();
    fs::remove_dir(dir).unwrap();
}

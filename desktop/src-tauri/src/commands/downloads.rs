use crate::network::CheckedRequest;
use tauri::{AppHandle, Manager, State};

use crate::state::AppState;
use crate::yandex::Yandex;

fn safe_name(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            other => other,
        })
        .collect::<String>()
        .trim()
        .to_string()
}

#[tauri::command]
pub fn default_download_dir(app: AppHandle) -> Result<String, String> {
    let dir = app
        .path()
        .audio_dir()
        .or_else(|_| app.path().download_dir())
        .map_err(|e| e.to_string())?
        .join("Mashiro");
    Ok(dir.to_string_lossy().to_string())
}

fn resolve_dir(app: &AppHandle, dir: Option<String>) -> Result<std::path::PathBuf, String> {
    if let Some(custom) = dir.map(|d| d.trim().to_string()).filter(|d| !d.is_empty()) {
        return Ok(std::path::PathBuf::from(custom));
    }
    Ok(app
        .path()
        .audio_dir()
        .or_else(|_| app.path().download_dir())
        .map_err(|e| e.to_string())?
        .join("Mashiro"))
}

#[tauri::command]
pub fn find_local_track(
    app: AppHandle,
    id: String,
    dir: Option<String>,
    include_playlists: Option<bool>,
) -> Result<Option<String>, String> {
    let root = resolve_dir(&app, dir)?;
    find_download(&root, &id, include_playlists.unwrap_or(false))
}

fn find_download(root: &std::path::Path, id: &str, include_playlists: bool) -> Result<Option<String>, String> {
    if !root.exists() {
        return Ok(None);
    }
    let marker = format!("[{id}]");
    let mut folders = Vec::new();
    let entries = std::fs::read_dir(root).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let path = entry.path();
        if include_playlists && entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            folders.push(path);
            continue;
        }
        if !path.is_file() {
            continue;
        }
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let ext = path.extension().and_then(|ext| ext.to_str()).unwrap_or_default();
        if stem.ends_with(&marker) && matches!(ext.to_ascii_lowercase().as_str(), "flac" | "mp3" | "m4a") {
            return Ok(Some(path.to_string_lossy().to_string()));
        }
    }
    for folder in folders {
        if let Ok(Some(file)) = find_download(&folder, id, false) {
            return Ok(Some(file));
        }
    }
    Ok(None)
}

#[tauri::command]
pub async fn download_track(
    app: AppHandle,
    id: String,
    name: String,
    quality: Option<String>,
    dir: Option<String>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let session = state.session()?;
    let client = Yandex::new(&session.token);
    let quality = quality.unwrap_or_else(|| "lossless".to_string());

    let target_dir = resolve_dir(&app, dir)?;
    std::fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;

    let stream = client.stream(&id, &quality).await?;
    let bytes = client.download_bytes(&stream.url).await?;

    let ext = match stream.codec.as_str() {
        "flac" => "flac",
        "aac" => "m4a",
        _ => "mp3",
    };
    let file = target_dir.join(format!("{} [{id}].{ext}", safe_name(&name)));
    std::fs::write(&file, bytes).map_err(|e| e.to_string())?;

    Ok(file.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn download_image(app: AppHandle, url: String, name: String) -> Result<String, String> {
    let mut clean = url.trim().to_string();
    if clean.starts_with('{') && clean.ends_with('}') {
        clean = clean[1..clean.len() - 1].to_string();
    }
    if clean.starts_with("//") {
        clean = format!("https:{clean}");
    } else if !clean.starts_with("http") {
        clean = format!("https://{clean}");
    }

    let bytes = crate::network::builder().build().expect("HTTP client")
        .get(&clean)
        .send_checked("Загрузка обложки")
        .await
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;

    let mut target = app
        .path()
        .picture_dir()
        .or_else(|_| app.path().download_dir())
        .map_err(|e| e.to_string())?
        .join("Mashiro");
    std::fs::create_dir_all(&target).ok();
    target.push(format!("{}.jpg", safe_name(&name)));
    std::fs::write(&target, &bytes).map_err(|e| e.to_string())?;

    Ok(target.to_string_lossy().to_string())
}

#[tauri::command]
pub fn remove_local_track(app: AppHandle, id: String, dir: Option<String>) -> Result<bool, String> {
    match find_local_track(app, id, dir, None)? {
        Some(path) => {
            std::fs::remove_file(path).map_err(|e| e.to_string())?;
            Ok(true)
        }
        None => Ok(false),
    }
}

#[tauri::command]
pub fn downloads_info(app: AppHandle, dir: Option<String>) -> Result<(u32, u64), String> {
    let root = resolve_dir(&app, dir)?;
    if !root.exists() {
        return Ok((0, 0));
    }
    let mut count = 0u32;
    let mut bytes = 0u64;
    for entry in std::fs::read_dir(&root)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() {
                count += 1;
                bytes += meta.len();
            }
        }
    }
    Ok((count, bytes / 1024 / 1024))
}

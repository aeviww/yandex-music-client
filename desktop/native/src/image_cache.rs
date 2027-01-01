use crate::{network::CheckedRequest, pixels, prefs_path, Yandex};
use eframe::egui::ColorImage;
use image::ImageFormat;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

const MAX_IMAGE: u64 = 12 * 1024 * 1024;
const MAX_CACHE: u64 = 96 * 1024 * 1024;
const MAX_ITEMS: usize = 2048;

pub(super) struct Artwork {
    pub image: ColorImage,
    pub original: Vec<u8>,
    pub format: ImageFormat,
}

fn cache_dir() -> Option<PathBuf> {
    Some(prefs_path()?.parent()?.join("native-artwork-v1"))
}

fn file_key(url: &str) -> String {
    format!("{}.img", hex::encode(Sha256::digest(url.as_bytes())))
}

fn decode(bytes: Vec<u8>, limit: u32) -> Result<Artwork, String> {
    let reader = image::ImageReader::new(std::io::Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(|error| error.to_string())?;
    let format = reader.format().ok_or("Неизвестный формат изображения")?;
    let img = reader.decode().map_err(|error| error.to_string())?;
    let img = if img.width() > limit || img.height() > limit {
        img.thumbnail(limit, limit)
    } else {
        img
    };
    Ok(Artwork {
        image: pixels(img),
        original: bytes,
        format,
    })
}

fn cached(path: &Path, limit: u32) -> Option<Artwork> {
    let file = File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(MAX_IMAGE + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MAX_IMAGE {
        return None;
    }
    decode(bytes, limit).ok()
}

fn save(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let dir = path.parent().ok_or(std::io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(bytes)?;
    file.persist(path).map_err(|error| error.error)?;
    // Reading the whole folder after every cover is slower than the cover itself.
    static SAVED: AtomicUsize = AtomicUsize::new(0);
    if SAVED.fetch_add(1, Ordering::Relaxed) % 32 == 0 {
        prune(dir, path);
    }
    Ok(())
}

fn image_files(dir: &Path) -> impl Iterator<Item = fs::DirEntry> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| {
            entry.file_type().is_ok_and(|kind| kind.is_file())
                && entry.path().extension().is_some_and(|ext| ext == "img")
        })
}

fn prune(dir: &Path, current: &Path) {
    let mut items: Vec<_> = image_files(dir)
        .filter_map(|entry| {
            let metadata = entry.metadata().ok()?;
            Some((metadata.modified().ok(), metadata.len(), entry.path()))
        })
        .collect();
    let mut size = items.iter().map(|(_, size, _)| size).sum::<u64>();
    let mut count = items.len();
    if size <= MAX_CACHE && count <= MAX_ITEMS {
        return;
    }
    items.sort_unstable_by_key(|(modified, _, _)| *modified);
    for (_, bytes, path) in items {
        if size <= MAX_CACHE && count <= MAX_ITEMS {
            break;
        }
        if path != current && fs::remove_file(path).is_ok() {
            size -= bytes;
            count -= 1;
        }
    }
}

pub(super) fn clear() {
    if let Some(dir) = cache_dir() {
        for entry in image_files(&dir) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

impl crate::App {
    pub(super) fn warm_artwork(&self, urls: impl IntoIterator<Item = String>, limit: usize) {
        let mut seen = std::collections::HashSet::new();
        let urls: Vec<_> = urls
            .into_iter()
            .filter(|url| seen.insert(url.clone()))
            .take(limit)
            .collect();
        if urls.is_empty() {
            return;
        }
        let Some(dir) = cache_dir() else {
            return;
        };
        let api = self.api.clone();
        tokio::spawn(async move {
            let missing = tokio::task::spawn_blocking(move || {
                urls.into_iter()
                    .filter(|url| !dir.join(file_key(url)).is_file())
                    .collect::<Vec<_>>()
            })
            .await
            .unwrap_or_default();
            for url in missing {
                let _ = load(&api, &url, 320).await;
            }
        });
    }
}

pub(super) async fn load_large(api: &Yandex, source: &str) -> Result<Artwork, String> {
    if let Some((prefix, size)) = source.rsplit_once('/') {
        if matches!(size, "200x200" | "300x300" | "400x400")
            && reqwest::Url::parse(source).is_ok_and(|url| {
                url.host_str()
                    .is_some_and(|host| host.ends_with(".yandex.net"))
            })
        {
            if let Ok(artwork) = load(api, &format!("{prefix}/1000x1000"), 1800).await {
                return Ok(artwork);
            }
        }
    }
    load(api, source, 1800).await
}

pub(super) async fn load(api: &Yandex, source: &str, limit: u32) -> Result<Artwork, String> {
    if let Some(local) = source.strip_prefix("local:") {
        let local = local.to_owned();
        return tokio::task::spawn_blocking(move || {
            decode(crate::music::embedded_cover(&local)?, limit)
        })
        .await
        .map_err(|error| error.to_string())?;
    }
    let path = cache_dir().map(|dir| dir.join(file_key(source)));
    if let Some(path) = path.clone() {
        if let Ok(Some(image)) = tokio::task::spawn_blocking(move || cached(&path, limit)).await {
            return Ok(image);
        }
    }
    let mut response = api
        .http
        .get(source)
        .send_checked("Обложка")
        .await?
        .error_for_status()
        .map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|error| error.to_string())? {
        if (bytes.len() + chunk.len()) as u64 > MAX_IMAGE {
            return Err("Изображение слишком большое".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    tokio::task::spawn_blocking(move || {
        let artwork = decode(bytes, limit)?;
        if let Some(path) = path {
            if let Err(error) = save(&path, &artwork.original) {
                eprintln!("Не удалось сохранить обложку в кеш: {error}");
            }
        }
        Ok(artwork)
    })
    .await
    .map_err(|error| error.to_string())?
}

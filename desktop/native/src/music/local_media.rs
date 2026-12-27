use super::*;
use lofty::{prelude::*, probe::Probe};

pub fn scan_folder(path: String) -> Result<Vec<TrackDto>, String> {
    if !std::path::Path::new(&path).is_dir() {
        return Err("Папка с музыкой недоступна".into());
    }
    let mut tracks = vec![];
    for e in walkdir::WalkDir::new(path)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
    {
        let p = e.path();
        if !matches!(
            p.extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_lowercase()
                .as_str(),
            "mp3" | "wav" | "ogg" | "flac" | "m4a" | "aac"
        ) {
            continue;
        }
        let mut t = TrackDto {
            id: format!("local:{}", p.display()),
            title: p
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            available: true,
            ..Default::default()
        };
        if let Ok(file) = Probe::open(p).and_then(|r| r.read()) {
            t.duration_ms = Some(file.properties().duration().as_millis() as _);
            if let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) {
                if let Some(title) = tag.title() {
                    t.title = title.into_owned();
                }
                if let Some(name) = tag.artist() {
                    t.artists.push(ArtistDto {
                        id: String::new(),
                        name: name.into_owned(),
                        cover_url: None,
                    })
                }
                t.album_title = tag.album().map(|s| s.into_owned());
                if !tag.pictures().is_empty() {
                    t.cover_url = Some(t.id.clone());
                }
            }
        }
        tracks.push(t);
    }
    tracks.sort_by_cached_key(|t| t.title.to_lowercase());
    Ok(tracks)
}
pub(crate) fn embedded_cover(path: &str) -> Result<Vec<u8>, String> {
    let file = Probe::open(path)
        .and_then(|p| p.read())
        .map_err(|error| error.to_string())?;
    let picture = file
        .primary_tag()
        .or_else(|| file.first_tag())
        .and_then(|tag| tag.pictures().first())
        .ok_or("Нет обложки")?;
    Ok(picture.data().to_vec())
}

impl App {
    pub fn scan(&mut self, path: String) {
        self.prefs.folder = path.clone();
        self.save_prefs();
        self.loading = true;
        let folder = path.clone();
        self.task(
            async move {
                tokio::task::spawn_blocking(move || scan_folder(path))
                    .await
                    .map_err(|e| e.to_string())?
            },
            move |a, r| {
                if a.prefs.folder != folder {
                    return;
                }
                if a.page == Page::Local {
                    a.loading = false;
                }
                match r {
                    Ok(t) => {
                        a.local = t;
                        if a.page == Page::Local {
                            a.content.tracks = a.local.clone();
                        }
                    }
                    Err(e) => a.error = e,
                }
            },
        );
    }
    pub fn art(&mut self, url: &str) -> Option<TextureId> {
        if let Some(v) = self.images.get(url) {
            return v.as_ref().map(TextureHandle::id);
        }
        if self.images.len() >= self.prefs.cache_size {
            let expired = self
                .images
                .iter()
                .filter(|(_, v)| v.is_some())
                .take(48)
                .map(|(k, _)| k.clone())
                .collect::<Vec<_>>();
            for key in expired {
                self.images.remove(&key);
                self.palettes.remove(&key);
            }
        }
        if self.images.len() >= self.prefs.cache_size {
            return None;
        }
        self.images.insert(url.into(), None);
        let key = url.to_string();
        let path = key.clone();
        let api = self.api.clone();
        let limit = self.limit.clone();
        self.task(
            async move {
                let _permit = limit.acquire().await.map_err(|e| e.to_string())?;
                crate::image_cache::load(&api, &path, 320)
                    .await
                    .map(|artwork| artwork.image)
            },
            move |a, r| {
                if a.images.contains_key(&key) {
                    match r {
                        Ok(img) => {
                            a.palettes.insert(key.clone(), wave::palette(&img));
                            a.images.insert(
                                key,
                                Some(a.ctx.load_texture("cover", img, TextureOptions::LINEAR)),
                            );
                        }
                        Err(_) => {
                            a.images.insert(key, Some(a.logo.clone()));
                        }
                    }
                }
            },
        );
        None
    }
}

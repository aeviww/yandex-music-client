use super::*;
use lofty::{file::TaggedFile, prelude::*, probe::Probe};
use std::path::Path;

fn read_tags(path: &Path) -> lofty::error::Result<TaggedFile> {
    Probe::open(path)?.guess_file_type()?.read()
}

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
            "mp3" | "wav" | "ogg" | "opus" | "flac" | "m4a" | "aac"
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
        if let Ok(file) = read_tags(p) {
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
    let file = read_tags(Path::new(path)).map_err(|error| error.to_string())?;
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
        if self.page == Page::Local { self.loading = true; }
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
                        if a.page == Page::Search && !a.view.by_line {
                            a.content.include_local_tracks(&a.local);
                        }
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
        let now = self.ctx.cumulative_pass_nr();
        if let Some(v) = self.images.get(url) {
            match self.view.image_use.get_mut(url) {
                Some(seen) => *seen = now,
                None => drop(self.view.image_use.insert(url.into(), now)),
            }
            return v.as_ref().map(TextureHandle::id);
        }
        if self.images.len() >= self.prefs.cache_size {
            // The covers unseen for the longest time go first, those on the screen always stay.
            let used = &self.view.image_use;
            let mut old: Vec<_> = self
                .images
                .iter()
                .filter(|(_, v)| v.is_some())
                .map(|(k, _)| (used.get(k).copied().unwrap_or(0), k.clone()))
                .filter(|(seen, _)| seen + 2 < now)
                .collect();
            old.sort_unstable();
            for (_, key) in old.into_iter().take(48) {
                self.images.remove(&key);
                self.palettes.remove(&key);
            }
            let images = &self.images;
            self.view.image_use.retain(|key, _| images.contains_key(key));
        }
        if self.images.len() >= self.prefs.cache_size * 2 {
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

impl Content {
    pub(crate) fn include_local_tracks(&mut self, local: &[TrackDto]) {
        self.tracks.retain(|t| !t.id.starts_with("local:"));
        let query = self.search_query.to_lowercase();
        let words: Vec<_> = query.split_whitespace().collect();
        if words.is_empty() {return}
        let mut matches: Vec<_> = local.iter().filter(|t| {
            let text = format!("{} {} {}", artist(t), t.title, t.album_title.as_deref().unwrap_or("")).to_lowercase();
            words.iter().all(|word| text.contains(word))
        }).cloned().collect();
        if !matches.is_empty() {
            if !self.search_order.is_empty() && !self.search_order.contains(&SearchCategory::Tracks) {
                self.search_order.insert(0,SearchCategory::Tracks);
            }
            matches.append(&mut self.tracks);
            self.tracks = matches;
        }
    }
}

#[test]
fn local_search_matches_all_words_and_preserves_catalog_tracks() {
    let mut c = Content {search_query:"Лето СЕВЕР".into(), tracks:vec![TrackDto{id:"7".into(),..Default::default()}],..Default::default()};
    let local = [TrackDto{id:"local:file.mp3".into(), title:"Лето".into(),album_title:Some("Север".into()),..Default::default()}];
    c.include_local_tracks(&local);
    c.include_local_tracks(&local);
    assert_eq!(c.tracks.len(),2);
    assert_eq!(c.tracks[0].id,"local:file.mp3");
    c.include_local_tracks(&[]);
    assert_eq!(c.tracks[0].id,"7");
}

#[tokio::test]
async fn local_opus_scans_plays_seeks_and_reaches_eof() {
    let directory = tempfile::tempdir().unwrap();
    let fixture = include_bytes!("../../tests/fixtures/japanese.opus");
    for name in ["最初.OPUS", "次の曲.ogg"] {
        std::fs::write(directory.path().join(name), fixture).unwrap();
    }
    std::fs::write(
        directory.path().join("短い曲.opus"),
        include_bytes!("../../tests/fixtures/short.opus"),
    ).unwrap();
    let tracks = scan_folder(directory.path().to_str().unwrap().into()).unwrap();
    assert_eq!(tracks.len(), 3);
    for track in &tracks {
        assert_eq!(track.title, "日本語の曲");
        assert_eq!(track.artists[0].name, "テスト");
        let path = track.id.strip_prefix("local:").unwrap();
        let duration_ms = if path.ends_with("短い曲.opus") { 350 } else { 1_250 };
        for offset in [Duration::ZERO, Duration::from_millis(duration_ms / 2)] {
            let started = media::local_file(path, offset).await.unwrap();
            assert!(started.seeked);
            let mut sound = started.sound;
            let state = started.state.unwrap();
            assert_eq!(sound.sample_rate(), 48_000);
            assert_eq!(sound.channels(), 2);
            let expected = 2 * 48 * (duration_ms as usize - offset.as_millis() as usize);
            let mut count = 0;
            let mut audible = false;
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            for sample in sound.by_ref() {
                assert!(std::time::Instant::now() < deadline, "Opus source never ended");
                if state.buffering() {
                    std::thread::sleep(Duration::from_millis(1));
                } else {
                    count += 1;
                    audible |= sample != 0;
                }
            }
            assert!(audible);
            assert_eq!(state.take_error(), None);
            assert_eq!(count, expected);
        }
    }
}

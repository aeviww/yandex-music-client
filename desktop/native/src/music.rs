use super::*;
use lofty::{prelude::*, probe::Probe};
use std::{fs::File, io::BufReader};
pub fn artist(t: &TrackDto) -> String {
    t.artists
        .iter()
        .map(|v| v.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}
pub fn clock(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    format!("{}:{:02}", s / 60, s % 60)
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
pub async fn load_cover(api: &Yandex, path: &str) -> Result<ColorImage, String> {
    if let Some(path) = path.strip_prefix("local:") {
        let f = Probe::open(path)
            .and_then(|p| p.read())
            .map_err(|e| e.to_string())?;
        let pic = f
            .primary_tag()
            .or_else(|| f.first_tag())
            .and_then(|t| t.pictures().first())
            .ok_or("Нет обложки")?;
        decode_art(pic.data())
    } else {
        decode_art(&api.download_bytes(path).await?)
    }
}
fn decode_art(bytes: &[u8]) -> Result<ColorImage, String> {
    let img = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
    Ok(pixels(img.thumbnail(320, 320)))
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
                load_cover(&api, &path).await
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
    pub fn current(&self) -> Option<&TrackDto> {
        self.player.queue.get(self.player.index)
    }
    pub fn pos(&self) -> i64 {
        self.player.sink.as_ref().map_or(0, |s| {
            s.get_pos().as_millis() as i64 + self.player.position_bias
        })
    }
    pub fn seek_to(&mut self, ms: i64) {
        if let Some(sink) = &self.player.sink {
            if self.current().is_some_and(|t| t.id.starts_with("neuro:")) {
                return;
            }
            let paused = sink.is_paused();
            if sink
                .try_seek(Duration::from_millis(ms.max(0) as u64))
                .is_ok()
            {
                self.player.position_bias = 0;
            } else {
                self.play_at(self.player.index, ms.max(0), paused);
            }
            self.ctx.request_repaint();
        }
    }
    pub fn playing(&self) -> bool {
        self.player
            .sink
            .as_ref()
            .is_some_and(|s| !s.is_paused() && !s.empty())
    }
    pub fn volume(&self) {
        if let Some(s) = &self.player.sink {
            s.set_volume(if self.player.muted {
                0.
            } else {
                self.prefs.volume
            });
        }
    }
    pub fn toggle(&mut self) {
        if let Some(s) = &self.player.sink {
            if !s.empty() {
                if s.is_paused() {
                    s.play()
                } else {
                    s.pause()
                }
                return;
            }
        }
        if self.player.loading {
            return;
        }
        if self.current().is_some() {
            self.play(self.player.index)
        } else {
            self.start(0)
        }
    }
    pub fn play_playlist(&mut self, owner: i64, kind: i64) {
        self.view.playlist_play_rev += 1;
        let rev = self.view.playlist_play_rev;
        if let Some(tracks) = self
            .view
            .playlists_cache
            .get(&(owner, kind))
            .filter(|t| !t.is_empty())
            .cloned()
        {
            self.player.wave = None;
            self.player.fetching = false;
            self.player.shuffle = false;
            self.player.queue = tracks;
            self.play(0);
            return;
        }
        let auth = self.auth_rev;
        let serial = self.player.serial;
        let api = self.api.clone();
        self.task(
            async move { api.playlist_tracks(owner, kind).await },
            move |a, r| {
                if a.auth_rev != auth
                    || a.view.playlist_play_rev != rev
                    || a.player.serial != serial
                {
                    return;
                }
                match r {
                    Ok(tracks) if !tracks.is_empty() => {
                        if a.view.playlists_cache.len() >= 16 {
                            if let Some(k) = a.view.playlists_cache.keys().next().copied() {
                                a.view.playlists_cache.remove(&k);
                            }
                        }
                        a.view.playlists_cache.insert((owner, kind), tracks.clone());
                        a.player.wave = None;
                        a.player.fetching = false;
                        a.player.shuffle = false;
                        a.player.queue = tracks;
                        a.play(0);
                    }
                    Ok(_) => a.error = "В плейлисте нет треков".into(),
                    Err(e) => a.error = e,
                }
            },
        );
    }
    pub fn start(&mut self, i: usize) {
        if i >= self.content.tracks.len() {
            return;
        }
        self.player.queue = self.content.tracks.clone();
        if self.page == Page::Wave {
            self.player.station = self.view.station.clone();
        }
        self.player.wave = self.content.session.clone();
        self.player.fetching = false;
        self.play(i)
    }
    pub fn play(&mut self, i: usize) {
        self.play_at(i, 0, false)
    }
    pub fn refresh_censor_catalog(&self) {
        let api = self.api.clone();
        self.task(async move { media::censor_refresh(&api).await }, |_, r| {
            if let Err(e) = r {
                eprintln!("[FckCensor] {e}");
            }
        });
    }
    pub fn reload_current_source(&mut self) {
        if self
            .current()
            .is_some_and(|t| !t.id.starts_with("local:") && !t.id.starts_with("neuro:"))
            && (self.player.sink.is_some() || self.player.loading)
        {
            let paused = self.player.sink.as_ref().is_some_and(|s| s.is_paused());
            self.play_at(self.player.index, self.pos(), paused);
        }
    }
    pub fn set_censor_original(&mut self, id: &str, original: bool) {
        let id = id.split(':').next().unwrap_or(id).to_owned();
        if original {
            self.prefs.censor_original.insert(id.clone());
        } else {
            self.prefs.censor_original.remove(&id);
        }
        self.save_prefs();
        if self
            .current()
            .is_some_and(|t| t.id.split(':').next() == Some(id.as_str()))
        {
            self.reload_current_source();
        }
    }
    pub fn change_quality(&mut self, key: &str) {
        if key == self.prefs.quality {
            return;
        }
        self.prefs.quality = key.into();
        self.save_prefs();
        if self.current().is_some_and(|t| !t.id.contains(':'))
            && (self.player.sink.is_some() || self.player.loading)
        {
            self.play_at(
                self.player.index,
                self.pos(),
                self.player.sink.as_ref().is_some_and(|s| s.is_paused()),
            );
        }
    }
    pub(crate) fn play_at(&mut self, i: usize, resume: i64, paused: bool) {
        let Some(track) = self.player.queue.get(i) else {
            return;
        };
        let id = track.id.clone();
        let room_mp3 = self
            .together
            .mp3
            .audio(&id)
            .or_else(|| self.fallback_audio(&id));
        let requested_id = id.clone();
        let using_room_mp3 = room_mp3.is_some();
        let guest = self.together.guest();

        self.player.position_bias = 0;
        self.player.stream_label.clear();
        for b in &self.meter.spectrum {
            b.store(0, std::sync::atomic::Ordering::Relaxed);
        }
        self.player.index = i;
        self.player.sink = None;
        self.player.serial += 1;
        self.player.loading = true;
        let serial = self.player.serial;
        let api = self.api.clone();
        let quality = self.prefs.quality.clone();
        let uid = self.uid;
        let censor = self.prefs.censor
            && !self
                .prefs
                .censor_original
                .contains(id.split(':').next().unwrap_or(&id));
        self.error.clear();
        if self.page == Page::Lyrics && (resume == 0 || self.content.lyrics.is_empty()) {
            self.load(Page::Lyrics, "Текст песни")
        }
        self.task(
            async move {
                if let Some(bytes) = room_mp3 {
                    return media::guarded(std::io::Cursor::new(bytes))
                        .map(|source| (source, "MP3 комнаты".into()));
                }
                if crate::together::is_room_file(&id) {
                    return Err("MP3 комнаты ещё недоступен".into());
                }
                if guest && uid == 0 {
                    return Err("Войди в Яндекс Музыку, чтобы слушать треки каталога".into());
                }
                if let Some(path) = id.strip_prefix("local:") {
                    let f = File::open(path).map_err(|e| e.to_string())?;
                    return media::guarded(BufReader::new(f)).map(|s| (s, "Локальный файл".into()));
                }
                media::source(&api, uid, &id, &quality, censor).await
            },
            move |a, r| {
                if serial != a.player.serial {
                    return;
                }
                a.player.loading = false;
                if r.is_err() && !using_room_mp3 && a.request_room_fallback(&requested_id) {
                    return;
                }
                let result = r.and_then(|(mut source, label)| {
                    if resume > 0 {
                        if source
                            .try_seek(Duration::from_millis(resume as u64))
                            .is_err()
                        {
                            a.error = "Этот формат не поддерживает перемотку".into();
                        } else {
                            a.player.position_bias = resume;
                        }
                    }
                    a.player.stream_label = label;
                    if a.player.stream.is_none() {
                        let (stream, handle) =
                            OutputStream::try_default().map_err(|e| e.to_string())?;
                        a.player.stream = Some(stream);
                        a.player.sink = Some(Sink::try_new(&handle).map_err(|e| e.to_string())?);
                        a.player.output = Some(handle);
                    } else {
                        a.player.sink = Some(
                            Sink::try_new(a.player.output.as_ref().ok_or("Нет аудиоустройства")?)
                                .map_err(|e| e.to_string())?,
                        );
                    }
                    if let Some(d) = source.total_duration() {
                        if let Some(track) = a.player.queue.get_mut(a.player.index) {
                            track.duration_ms = Some(d.as_millis() as _);
                        }
                    }
                    if paused {
                        if let Some(s) = &a.player.sink {
                            s.pause();
                        }
                    }
                    a.volume();
                    a.apply_eq();
                    let source = audio::Audio::new(source, a.meter.clone());
                    let source = if resume > 0 { source.fade_in() } else { source };
                    a.player.sink.as_ref().unwrap().append(source);
                    a.begin_stats();
                    Ok(())
                });
                if let Err(e) = result {
                    a.error = e;
                }
            },
        );
    }
    pub fn next(&mut self, auto: bool) {
        let n = self.player.queue.len();
        if n == 0 {
            return;
        }
        let i = self.player.index;
        if auto && self.player.repeat == 2 {
            self.play(i)
        } else if self.player.shuffle && n > 1 {
            use rand::Rng;
            self.play((i + rand::thread_rng().gen_range(1..n)) % n)
        } else if i + 1 < n {
            self.play(i + 1)
        } else if let Some(session) = self.player.wave.clone() {
            if self.player.fetching {
                return;
            }
            self.player.fetching = true;
            let station = self.player.station.clone();
            let y = self.api.clone();
            let ids = self
                .player
                .queue
                .iter()
                .rev()
                .take(5)
                .map(|t| t.id.clone())
                .collect::<Vec<_>>();
            let serial = self.player.serial;
            self.task(
                async move {
                    y.wave_session(&station, Some(&session), &ids, None, None)
                        .await
                },
                move |a, r| {
                    a.player.fetching = false;
                    if serial != a.player.serial {
                        return;
                    }
                    match r {
                        Ok(w) if !w.tracks.is_empty() => {
                            a.player.queue.extend(w.tracks);
                            if matches!(a.page, Page::Wave | Page::Queue) {
                                a.content.tracks = a.player.queue.clone()
                            }
                            a.play(n)
                        }
                        Ok(_) => a.error = "Волна закончилась".into(),
                        Err(e) => a.error = e,
                    }
                },
            );
        } else if !auto || self.player.repeat == 1 {
            self.play(0)
        }
    }
    pub fn rate(&mut self, id: String, dislike: bool) {
        if self.uid == 0 || id.is_empty() || id.starts_with("local:") || id.starts_with("neuro:") {
            return;
        }
        let uid = self.uid;
        let api = self.api.clone();
        let remove = if dislike {
            self.page == Page::Disliked
        } else {
            self.liked.contains(&id)
        };
        let rev = self.auth_rev;
        self.task(
            async move {
                api.set_like(uid, &id, dislike, remove).await?;
                Ok(id)
            },
            move |a, r| {
                if a.auth_rev == rev {
                    match r {
                        Ok(id) => {
                            if remove || dislike {
                                a.liked.remove(&id);
                            } else {
                                a.liked.insert(id.clone());
                            }
                            if (a.page == Page::Liked && (remove || dislike))
                                || (a.page == Page::Disliked && dislike && remove)
                            {
                                a.content.tracks.retain(|t| t.id != id);
                            }
                        }
                        Err(e) => a.error = e,
                    }
                }
            },
        );
    }
}

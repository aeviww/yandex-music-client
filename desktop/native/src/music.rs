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
pub(super) fn embedded_cover(path: &str) -> Result<Vec<u8>, String> {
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
    pub fn current(&self) -> Option<&TrackDto> {
        self.player.queue.get(self.player.index)
    }
    pub fn pos(&self) -> i64 {
        let missed = self
            .player
            .stream_status
            .as_ref()
            .map_or(0, |state| state.silent_ms());
        let played = self
            .player
            .sink
            .as_ref()
            .map_or(0, |sink| sink.get_pos().as_millis() as i64);
        self.player.position_bias + (played - missed).max(0)
    }
    pub fn seek_to(&mut self, ms: i64) {
        if let Some(sink) = &self.player.sink {
            if self.current().is_some_and(|t| t.id.starts_with("neuro:")) {
                return;
            }
            let paused = sink.is_paused();
            if self.player.stream_status.is_none()
                && sink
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
            .catalog_cache
            .playlist((owner, kind))
            .filter(|t| !t.is_empty())
            .map(<[TrackDto]>::to_vec)
        {
            self.player.wave = None;
            self.player.fetching = false;
            self.player.shuffle = false;
            self.player.queue = self.order_playlist_tracks((owner, kind), tracks, 0).0;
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
                        a.view.catalog_cache.save_playlist((owner, kind), &tracks);
                        a.player.wave = None;
                        a.player.fetching = false;
                        a.player.shuffle = false;
                        a.player.queue = a.order_playlist_tracks((owner, kind), tracks, 0).0;
                        a.play(0);
                    }
                    Ok(_) => a.error = "В плейлисте нет треков".into(),
                    Err(e) => a.error = e,
                }
            },
        );
    }
    pub(super) fn play_artist(&mut self, id: &str, shuffle: bool) {
        self.view.playlist_play_rev += 1;
        let revision = self.view.playlist_play_rev;
        if let Some(tracks) = self
            .view
            .catalog_cache
            .artist(&Page::ArtistTracks(id.into()))
            .map(|cached| cached.tracks.clone())
        {
            self.start_artist_queue(tracks, shuffle);
            return;
        }
        let id = id.to_owned();
        self.view.artist_play_pending = Some((id.clone(), revision));
        let api = self.api.clone();
        let auth = self.auth_rev;
        let serial = self.player.serial;
        let fetch_id = id.clone();
        self.task(
            async move { api.artist_tracks(&fetch_id).await },
            move |app, result| {
                if app
                    .view
                    .artist_play_pending
                    .as_ref()
                    .is_some_and(|(_, job)| *job == revision)
                {
                    app.view.artist_play_pending = None;
                }
                if app.auth_rev != auth {
                    return;
                }
                let active_request =
                    app.view.playlist_play_rev == revision && app.player.serial == serial;
                match result {
                    Ok(tracks) => {
                        app.remember_artist_tracks(id, tracks.clone());
                        if active_request {
                            app.start_artist_queue(tracks, shuffle);
                        }
                    }
                    Err(error) if active_request => app.error = error,
                    Err(_) => {}
                }
            },
        );
    }

    fn start_artist_queue(&mut self, tracks: Vec<TrackDto>, shuffle: bool) {
        if tracks.is_empty() {
            self.error = "У артиста пока нет доступных треков".into();
            return;
        }
        self.player.wave = None;
        self.player.fetching = false;
        self.player.shuffle = shuffle;
        self.player.queue = tracks;
        let index = if shuffle {
            rand::random::<usize>() % self.player.queue.len()
        } else {
            0
        };
        self.play(index);
    }

    pub fn start(&mut self, i: usize) {
        if i >= self.content.tracks.len() {
            return;
        }
        let tracks = self.content.tracks.clone();
        let (queue, index) = match self.page {
            Page::Playlist(owner, kind) => self.order_playlist_tracks((owner, kind), tracks, i),
            _ => (tracks, i),
        };
        self.player.queue = queue;
        if self.page == Page::Wave {
            self.player.station = self.view.station.clone();
        }
        self.player.wave = self.content.session.clone();
        self.player.fetching = false;
        self.play(index)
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
    pub fn retry_censor_catalog(&self) {
        let api = self.api.clone();
        let serial = self.player.serial;
        self.task(
            async move { media::refresh_catalog(&api, true).await },
            move |app, result| {
                if result.is_ok() && app.prefs.censor && app.player.serial == serial {
                    app.reload_current_source();
                }
            },
        );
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
        let request = self.track_request(&id);
        let cached = self
            .player
            .prepared
            .as_ref()
            .filter(|(key, _)| key == &request)
            .and_then(|(_, prepared)| prepared.reusable());
        let prefetch = self
            .player
            .prefetch
            .take()
            .filter(|next| next.request == request);
        let active_request = request.clone();
        let offset = Duration::from_millis(resume.max(0) as u64);
        let room_mp3 = self
            .together
            .mp3
            .audio(&id)
            .or_else(|| self.fallback_audio(&id));
        let requested_id = id.clone();
        let using_room_mp3 = room_mp3.is_some();
        let guest = self.together.guest();

        self.player.position_bias = resume.max(0);
        self.player.stream_status = None;
        self.player.shuffle_next = None;
        self.player.fetching = false;
        self.player.wave_advance = false;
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
        let uid = self.uid;
        self.error.clear();
        if self.page == Page::Lyrics && (resume == 0 || self.content.lyrics.is_empty()) {
            self.load(Page::Lyrics, "Текст песни")
        }
        self.task(
            async move {
                if let Some(bytes) = room_mp3 {
                    return media::guarded(std::io::Cursor::new(bytes))
                        .map(|source| media::Started::local(source, "MP3 комнаты", offset));
                }
                if crate::together::is_room_file(&id) {
                    return Err("MP3 комнаты ещё недоступен".into());
                }
                if guest && uid == 0 {
                    return Err("Войди в Яндекс Музыку, чтобы слушать треки каталога".into());
                }
                if let Some(path) = id.strip_prefix("local:") {
                    let f = File::open(path).map_err(|e| e.to_string())?;
                    return media::guarded(BufReader::new(f))
                        .map(|source| media::Started::local(source, "Локальный файл", offset));
                }
                media::source(&api, request, cached, prefetch, offset).await
            },
            move |a, r| {
                if serial != a.player.serial {
                    return;
                }
                a.player.loading = false;
                if r.is_err() && !using_room_mp3 && a.request_room_fallback(&requested_id) {
                    return;
                }
                let result = r.and_then(|started| {
                    let media::Started {
                        sound: source,
                        label,
                        state,
                        cached,
                        seeked,
                    } = started;
                    if !seeked {
                        a.player.position_bias = 0;
                        a.error = "Этот формат не поддерживает перемотку".into();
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
                    a.player.stream_status = state;
                    a.player.prepared = cached.map(|prepared| (active_request, prepared));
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
                    a.player.position_bias = 0;
                    a.error = e;
                }
            },
        );
    }

    fn track_request(&self, id: &str) -> media::TrackRequest {
        media::TrackRequest {
            id: id.into(),
            quality: self.prefs.quality.clone(),
            censor: self.prefs.censor
                && !self
                    .prefs
                    .censor_original
                    .contains(id.split(':').next().unwrap_or(id)),
        }
    }

    fn next_index(&mut self, auto: bool) -> Option<usize> {
        let count = self.player.queue.len();
        if count == 0 {
            return None;
        }
        let current = self.player.index;
        if auto && self.player.repeat == 2 {
            Some(current)
        } else if self.player.shuffle && count > 1 {
            use rand::Rng;
            let index = self
                .player
                .shuffle_next
                .filter(|&index| index < count && index != current)
                .unwrap_or_else(|| (current + rand::thread_rng().gen_range(1..count)) % count);
            self.player.shuffle_next = Some(index);
            Some(index)
        } else if current + 1 < count {
            Some(current + 1)
        } else if self.player.wave.is_none() && (!auto || self.player.repeat == 1) {
            Some(0)
        } else {
            None
        }
    }

    pub(super) fn preload_next(&mut self) {
        if self.uid == 0 || self.together.guest() {
            self.player.prefetch = None;
            return;
        }
        let Some(index) = self.next_index(self.prefs.autoplay) else {
            self.player.prefetch = None;
            if self.player.wave.is_some()
                && self.player.wave_prefetch_serial != Some(self.player.serial)
            {
                let left = self
                    .current()
                    .and_then(|track| track.duration_ms)
                    .map(|total| total - self.pos());
                if left.is_some_and(|left| (0..=12_000).contains(&left)) {
                    self.player.wave_prefetch_serial = Some(self.player.serial);
                    self.request_wave_batch(false);
                }
            }
            return;
        };
        let id = self.player.queue[index].id.as_str();
        if index == self.player.index
            || id.is_empty()
            || id.starts_with("local:")
            || id.starts_with("neuro:")
            || crate::together::is_room_file(id)
        {
            self.player.prefetch = None;
            return;
        }
        let request = self.track_request(id);
        if !self
            .player
            .prefetch
            .as_ref()
            .is_some_and(|job| job.request == request)
        {
            self.player.prefetch = Some(media::Prefetch::new(self.api.clone(), request));
        }
    }

    pub(super) fn track_loading(&self) -> bool {
        self.player.loading
            || (self.playing()
                && self
                    .player
                    .stream_status
                    .as_ref()
                    .is_some_and(|status| status.buffering()))
    }

    pub fn next(&mut self, auto: bool) {
        if let Some(index) = self.next_index(auto) {
            self.play(index);
        } else {
            self.request_wave_batch(true);
        }
    }

    fn request_wave_batch(&mut self, advance: bool) {
        let Some(session) = self.player.wave.clone() else {
            return;
        };
        let index = self.player.queue.len();
        if index == 0 {
            return;
        }
        self.player.wave_advance |= advance;
        if self.player.fetching {
            return;
        }
        self.player.fetching = true;
        let station = self.player.station.clone();
        let api = self.api.clone();
        let ids = self
            .player
            .queue
            .iter()
            .rev()
            .take(5)
            .map(|track| track.id.clone())
            .collect::<Vec<_>>();
        let serial = self.player.serial;
        self.task(
            async move {
                api.wave_session(&station, Some(&session), &ids, None, None)
                    .await
            },
            move |app, result| {
                if serial != app.player.serial {
                    return;
                }
                app.player.fetching = false;
                let advance = std::mem::take(&mut app.player.wave_advance);
                match result {
                    Ok(wave) if !wave.tracks.is_empty() => {
                        let next = if advance && app.player.index + 1 < app.player.queue.len() {
                            app.player.index + 1
                        } else {
                            app.player.queue.len()
                        };
                        app.player.queue.extend(wave.tracks);
                        if matches!(app.page, Page::Wave | Page::Queue) {
                            app.content.tracks = app.player.queue.clone();
                        }
                        if advance {
                            app.play(next);
                        }
                    }
                    Ok(_) if advance => app.error = "Волна закончилась".into(),
                    Err(error) if advance => app.error = error,
                    _ => {}
                }
            },
        );
    }

    pub fn rate(&mut self, id: String, dislike: bool) {
        if self.uid == 0 || id.is_empty() || id.starts_with("local:") || id.starts_with("neuro:") {
            return;
        }
        if !self.view.rating_pending.insert(id.clone()) {
            return;
        }
        let pending_id = id.clone();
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
                    a.view.rating_pending.remove(&pending_id);
                    match r {
                        Ok(id) => {
                            if remove || dislike {
                                a.liked.remove(&id);
                            } else {
                                a.liked.insert(id.clone());
                            }
                            if a.page == Page::Library {
                                a.content.library.set_track_liked(&id, !remove && !dislike);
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

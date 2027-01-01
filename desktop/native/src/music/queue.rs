use super::*;

impl App {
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
    pub(crate) fn play_artist(&mut self, id: &str, shuffle: bool) {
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
        self.player.wave_batches = self.content.wave_batches.clone();
        self.player.fetching = false;
        self.play(index)
    }
    /// Takes one track out of the queue; the one playing now stays.
    pub(crate) fn remove_from_queue(&mut self, index: usize) {
        if index == self.player.index || index >= self.player.queue.len() || self.together.guest() {
            return;
        }
        self.player.queue.remove(index);
        if index < self.player.index {
            self.player.index -= 1;
        }
        self.player.shuffle_next = None;
    }
    pub(super) fn next_index(&mut self, auto: bool) -> Option<usize> {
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
        } else if self.player.wave.is_none() && (self.player.repeat == 1 || self.prefs.queue_end == preferences::QueueEnd::Repeat) {
            Some(0)
        } else {
            None
        }
    }

    pub(crate) fn preload_next(&mut self) {
        if self.preview_active() || self.uid == 0 || self.together.guest() {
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

    pub fn next(&mut self, auto: bool) {
        if self.preview_active() { self.preview_next(); return; }
        if let Some(index) = self.next_index(auto) {
            self.play(index);
        } else {
            if self.player.wave.is_some() {
                self.request_wave_batch(true);
            } else if self.prefs.queue_end == preferences::QueueEnd::Wave && self.uid > 0 && !self.together.guest() && !self.player.queue.is_empty() {
                self.continue_with_wave();
            } else if let Some(sink) = &self.player.sink {
                sink.pause();
            }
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
                        if let Some(batch) = wave.batch_id {
                            for track in &wave.tracks {
                                app.player.wave_batches.insert(track.id.clone(), batch.clone());
                            }
                        }
                        app.player.queue.extend(wave.tracks);
                        if matches!(app.page, Page::Wave | Page::Queue) {
                            app.content.tracks = app.player.queue.clone();
                            app.content.wave_batches = app.player.wave_batches.clone();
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

    fn continue_with_wave(&mut self) {
        if self.player.fetching { return; }
        let Some(seed) = self.player.queue.last().map(|t| t.id.clone()) else { return; };
        let key = rating_key(&seed);
        let station = if !key.is_empty() && key.bytes().all(|b| b.is_ascii_digit()) {
            format!("track:{key}")
        } else {
            // Never disclose a local file path as a remote station seed.
            "user:onyourwave".into()
        };
        let serial = self.player.serial;
        let auth = self.auth_rev;
        let api = self.api.clone();
        let existing: HashSet<_> = self.player.queue.iter().map(|track| rating_key(&track.id).to_owned()).collect();
        self.player.fetching = true;
        self.task(async move {
            let wave = api.wave_session(&station, None, &[], None, None).await?;
            if !wave.tracks.is_empty() {
                let _ = api.feedback(&station, wave.radio_session_id.as_deref(), "radioStarted", None, wave.batch_id.as_deref(), None, None).await;
            }
            Ok((station, wave))
        }, move |a, result| {
            if a.auth_rev != auth || a.player.serial != serial { return; }
            a.player.fetching = false;
            match result {
                Ok((station, wave)) => {
                    let mut seen = HashSet::new();
                    let all: Vec<_> = wave.tracks.into_iter().filter(|t| rating_key(&t.id) != rating_key(&seed) && seen.insert(rating_key(&t.id).to_owned())).collect();
                    let fresh: Vec<_> = all.iter().filter(|t| !existing.contains(rating_key(&t.id))).cloned().collect();
                    let tracks = if fresh.is_empty() { all } else { fresh };
                    if tracks.is_empty() {
                        a.error = "Волна не вернула новых треков".into();
                        return;
                    }
                    a.player.station = station;
                    a.player.wave = wave.radio_session_id;
                    a.player.wave_batches.clear();
                    if let Some(batch) = wave.batch_id {
                        for t in &tracks { a.player.wave_batches.insert(t.id.clone(), batch.clone()); }
                    }
                    let next = a.player.queue.len();
                    a.player.queue.extend(tracks);
                    if matches!(a.page, Page::Wave | Page::Queue) {
                        a.content.tracks = a.player.queue.clone();
                        a.content.session = a.player.wave.clone();
                        a.content.wave_batches = a.player.wave_batches.clone();
                    }
                    a.play(next);
                }
                Err(error) => a.error = error,
            }
        });
    }

}

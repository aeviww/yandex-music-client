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
        if matches!(self.page, Page::Wave | Page::Queue) && self.content.session.is_some()
            && self.player.wave == self.content.session
        {
            // The Wave and Queue pages mirror the live queue; don't restart the rotor.
            self.play(index);
            return;
        }
        let same_station = self.page == Page::Wave && self.player.wave.is_some()
            && self.player.station == self.view.station;
        self.wave_end_feedback(false);
        if !same_station {
            self.player.wave_seen.clear();
            self.player.wave_played.clear();
        }
        self.player.queue = queue;
        self.player.wave = self.content.session.clone();
        self.player.wave_seeds = self.content.wave_seeds.clone();
        self.player.wave_batches = self.content.wave_batches.clone();
        self.player.wave_sessions.clear();
        if self.page == Page::Wave {
            self.player.station = self.view.station.clone();
            self.player.shuffle = false;
            if let Some(session) = self.player.wave.clone() {
                for track in &self.player.queue {
                    self.player.wave_seen.push(track.id.clone());
                    self.player.wave_sessions.insert(track.id.clone(), session.clone());
                }
            }
        }
        self.player.fetching = false;
        self.play(index);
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
        self.sync_wave_view();
    }
    pub(super) fn wave_next_index(&self, from: usize) -> Option<usize> {
        self.player.queue.iter().enumerate().skip(from).find_map(|(index, track)| {
            let id = rating_key(&track.id);
            (!self.player.wave_played.contains(id) &&
                (!self.prefs.auto_skip_disliked || !self.is_disliked(id))).then_some(index)
        })
    }

    pub(super) fn next_index(&mut self, auto: bool) -> Option<usize> {
        let count = self.player.queue.len();
        if count == 0 {
            return None;
        }
        let current = self.player.index;
        if auto && self.player.repeat == 2 {
            Some(current)
        } else if self.player.wave.is_some() && !self.together.guest() {
            self.wave_next_index(current + 1)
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
        self.wave_end_feedback(auto);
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

}

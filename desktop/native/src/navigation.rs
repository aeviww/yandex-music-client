use super::*;

impl App {
    pub(super) fn open(&mut self, page: Page, title: &str) {
        if self.uid == 0 && !matches!(page, Page::Local | Page::Lyrics | Page::Settings) {
            return;
        }
        if self.page != page && !self.login {
            self.back.push((
                self.page.clone(),
                self.content.title.clone(),
                self.query.clone(),
            ));
        }
        self.load(page, title);
    }
    pub(super) fn load(&mut self, page: Page, title: &str) {
        if self.uid == 0 && !matches!(page, Page::Local | Page::Lyrics) {
            return;
        }
        self.auto_wave = false;
        self.rev += 1;
        let rev = self.rev;
        self.view.entered = self.ctx.input(|i| i.time);
        self.view.last_lyric = None;
        if page != Page::Lyrics && self.view.fullscreen {
            self.ctx
                .send_viewport_cmd(ViewportCommand::Fullscreen(false));
            self.view.fullscreen = false;
        }
        self.view.create = false;
        self.view.queue_playlist_tracks = None;
        self.page = page.clone();
        self.error.clear();
        self.filter.clear();
        self.tab = 0;
        self.content = Content {
            title: title.into(),
            ..Default::default()
        };
        self.loading = false;
        let cache_key = if let Page::Playlist(u, k) = page {
            Some((u, k))
        } else {
            None
        };
        if let Some(tracks) = cache_key.and_then(|k| self.view.playlists_cache.get(&k)) {
            self.content.tracks = tracks.clone();
        }
        match page {
            Page::Local => {
                self.content.tracks = self.local.clone();
                return;
            }
            Page::Queue => {
                self.content.tracks = self.player.queue.clone();
                self.content.session = self.player.wave.clone();
                return;
            }
            Page::Pinned => {
                self.content.tracks = self.view.track_pins.tracks.clone();
                return;
            }
            Page::Stats | Page::Settings => return,
            Page::Search if self.query.trim().is_empty() => return,
            Page::Playlist(u, k) => {
                self.content.cover = self
                    .playlists
                    .iter()
                    .find(|p| p.kind == k && p.owner_uid.unwrap_or(self.uid) == u)
                    .and_then(|p| p.cover_url.clone())
            }
            _ => {}
        }
        if self.uid == 0 {
            if page == Page::Lyrics {
                return;
            }
            self.error = "Для доступа к Яндекс Музыке войди в аккаунт".into();
            return;
        }
        let api = self.api.clone();
        let uid = self.uid;
        let q = self.query.trim().to_owned();
        let by_line = self.view.by_line;
        let station_id = self.view.station.clone();
        if page == Page::Wave && self.view.stations.len() == 1 {
            let y = api.clone();
            let auth = self.auth_rev;
            self.task(async move { y.wheel().await }, move |a, r| {
                if auth == a.auth_rev {
                    if let Ok(items) = r {
                        for item in items {
                            let id = item.station.unwrap_or(item.id);
                            if !id.is_empty() && !a.view.stations.iter().any(|v| v.0 == id) {
                                a.view.stations.push((id, item.name));
                            }
                        }
                    }
                }
            });
        }
        let track = self.current().cloned().unwrap_or_default();
        let source = self.prefs.text.provider;
        let known_track = if let Page::Track(ref id) = page {
            self.player.queue.iter().find(|t| t.id == *id).cloned()
        } else {
            None
        };
        self.loading = self.content.tracks.is_empty();
        self.task(
            async move {
                let mut c = Content::default();
                match page {
                    Page::Home => {
                        let (albums, neuro) = tokio::join!(api.new_releases(), api.neuro_items());
                        c.neuro = neuro.unwrap_or_default();
                        c.albums = if c.neuro.is_empty() {
                            albums?
                        } else {
                            albums.unwrap_or_default()
                        };
                    }
                    Page::Search => {
                        if by_line {
                            c.hits = lines::search_lyric_line(
                                q,
                                vec!["genius".into(), "netease".into()],
                            )
                            .await?;
                            return Ok(c);
                        }
                        let s = api.search(&q).await?;
                        c.tracks = s.tracks;
                        c.artists = s.artists;
                        c.albums = s.albums;
                    }
                    Page::Liked => c.tracks = api.liked_tracks(uid).await?,
                    Page::Disliked => {
                        c.tracks = api.tracks_by_ids(&api.disliked_ids(uid).await?).await?
                    }
                    Page::Collection => {
                        c.albums = api.liked_albums(uid).await?;
                        c.artists = api.liked_artists(uid).await?;
                    }
                    Page::Library => {
                        let (likes, lists) =
                            tokio::try_join!(api.liked_ids(uid), api.playlists(uid))?;
                        let mut ids = likes;
                        for batch in lists
                            .iter()
                            .filter(|p| p.owner_uid.unwrap_or(uid) == uid)
                            .map(|p| p.kind.to_string())
                            .collect::<Vec<_>>()
                            .chunks(40)
                        {
                            for list in api.playlists_track_ids(uid, &batch.join(",")).await? {
                                ids.extend(list.track_ids);
                            }
                        }
                        let mut seen = HashSet::new();
                        ids.retain(|id| seen.insert(id.clone()));
                        c.tracks = api.tracks_by_ids(&ids).await?;
                    }
                    Page::Playlist(u, k) => c.tracks = api.playlist_tracks(u, k).await?,
                    Page::Artist(id) => {
                        let (info, tracks) = tokio::join!(api.artist(&id), api.artist_tracks(&id));
                        if let Ok(ar) = info {
                            c.cover = ar.cover_url;
                            c.bio = ar.description.unwrap_or_default();
                            c.genres = ar
                                .genres
                                .into_iter()
                                .take(3)
                                .collect::<Vec<_>>()
                                .join(" / ");
                            c.albums = ar.albums;
                            c.details = ar
                                .listeners
                                .map(|n| format!("{n} слушателей в месяц"))
                                .unwrap_or_default();
                            if let Some(n) = ar.likes {
                                if !c.details.is_empty() {
                                    c.details.push_str("  ·  ")
                                }
                                c.details.push_str(&format!("{n} лайков"));
                            }
                            c.tracks = tracks.unwrap_or(ar.tracks);
                        } else {
                            c.tracks = tracks?;
                        }
                    }
                    Page::Track(id) => {
                        let meta = api.track_info(&id).await;
                        if let Ok(m) = meta {
                            c.details = [m.album, m.year.map(|v| v.to_string()), m.genre, m.label]
                                .into_iter()
                                .flatten()
                                .collect::<Vec<_>>()
                                .join("  ·  ");
                        }
                        if let Some(t) = known_track {
                            c.cover = t.cover_url.clone();
                            c.tracks.insert(0, t);
                        } else if let Ok(mut tracks) = api.tracks_by_ids(&[id.clone()]).await {
                            if let Some(t) = tracks.pop() {
                                c.cover = t.cover_url.clone();
                                c.tracks.insert(0, t);
                            }
                        }
                    }
                    Page::Album(id) => {
                        let album = api.album(&id).await?;
                        c.tracks = album.tracks;
                        c.cover = album.cover_url;
                    }
                    Page::Similar(id) => c.tracks = api.similar_tracks(&id).await?,
                    Page::Wave => {
                        let (wave, station) = tokio::join!(
                            api.wave_session(&station_id, None, &[], None, None),
                            api.station_info(&station_id)
                        );
                        c.station = station.ok();
                        let w = wave?;
                        c.tracks = w.tracks;
                        c.session = w.radio_session_id;
                    }
                    Page::Lyrics => {
                        crate::lyrics::load(&api, &track, source, &mut c).await?;
                    }
                    _ => {}
                }
                Ok(c)
            },
            move |a, r| {
                if rev == a.rev {
                    a.loading = false;
                    match r {
                        Ok(mut c) => {
                            c.title = std::mem::take(&mut a.content.title);
                            c.cover = c.cover.or(a.content.cover.take());
                            if let Some(key) = cache_key {
                                if a.view.playlists_cache.len() >= 16 {
                                    if let Some(k) = a.view.playlists_cache.keys().next().copied() {
                                        a.view.playlists_cache.remove(&k);
                                    }
                                }
                                a.view.playlists_cache.insert(key, c.tracks.clone());
                            }
                            if matches!(a.page, Page::Track(_)) {
                                if let Some(t) = a.content.tracks.first() {
                                    c.tracks.retain(|x| x.id != t.id);
                                    c.cover = c.cover.or(a.content.cover.take());
                                    c.tracks.insert(0, t.clone());
                                }
                            }
                            a.content = c;
                            if a.auto_wave {
                                a.auto_wave = false;
                                a.start(0)
                            }
                        }
                        Err(e) => a.error = e,
                    }
                }
            },
        );
    }
}

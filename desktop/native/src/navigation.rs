//! Page routing and asynchronous catalogue navigation.
use super::*;
mod cache;
pub(crate) use cache::{ArtistProfile, CachedArtistPage};

/// Pages worth showing again before the server answers.
fn keeps(page: &Page) -> bool {
    matches!(page, Page::Home | Page::Liked | Page::Disliked | Page::Collection | Page::Album(_))
}

/// One recommendation wheel per account, shared by Home and My Wave.
#[derive(Default)]
pub(super) struct WheelRecommendations {
    pub(super) items: Vec<WheelItemDto>,
    pub(super) loading: bool,
    pub(super) failed: bool,
    pub(super) revision: u64,
    pub(super) notice: Option<&'static str>,
    pub(super) shake: Option<WheelItemRef>,
    source: Option<WheelSource>,
    pending: Vec<serde_json::Value>,
    viewed: std::collections::VecDeque<(String, String, String)>,
    requested: bool,
}

fn mix_set(items: &[WheelItemDto]) -> HashSet<Vec<String>> {
    items.iter().filter_map(|item| {
        let station = item.station.as_deref()?;
        if station == "user:onyourwave" { return None; }
        let mut seeds = yandex::wave_seeds(station);
        seeds.sort();
        (!seeds.is_empty()).then_some(seeds)
    }).collect()
}

impl WheelRecommendations {
    pub(super) fn feedback(&mut self, item: Option<&WheelItemRef>, clicked: bool) {
        let Some(item) = item else { return; };
        if !clicked {
            let key = item.view_key();
            if self.viewed.contains(&key) { return; }
            if self.viewed.len() >= 512 { self.viewed.pop_front(); }
            self.viewed.push_back(key);
        }
        // Keep only recent interaction events, never an unbounded analytics queue.
        if self.pending.len() >= 128 { self.pending.remove(0); }
        self.pending.push(item.event(clicked));
    }

    fn accept(&mut self, mut wheel: yandex::WheelLoad, manual: bool, feedback_count: usize) {
        let old = mix_set(&self.items);
        let fresh = mix_set(&wheel.items);
        let distinct = old != fresh;
        // Only non-sensitive counts and outcome, never the wheel/card IDs,
        // seeds, track data, account information or request contents.
        eprintln!("[wheel] source={:?} mixes_before={} mixes_after={} distinct={} feedback_count={}",
            wheel.source, old.len(), fresh.len(), distinct, feedback_count);
        if wheel.shake.is_some() {
            self.shake = wheel.shake.take();
        } else if wheel.source != WheelSource::Contexts && !fresh.is_empty() {
            self.shake = None;
        }
        if wheel.source == WheelSource::Contexts {
            self.notice = Some("Яндекс Музыка не вернула новое колесо; доступны контексты");
            // Do not replace personalized recommendations with a static
            // settings list when refreshing an already populated wheel.
            if !old.is_empty() && self.source != Some(WheelSource::Contexts) { return; }
        } else if fresh.is_empty() {
            self.failed = true;
            self.notice = Some("Яндекс Музыка не вернула новых миксов");
            wheel.items.retain(|item| item.station.is_none());
            if wheel.items.is_empty() { return; }
            wheel.items.extend(self.items.iter().filter(|item| item.station.is_some()).cloned());
        } else if manual && !distinct {
            self.notice = Some("Яндекс Музыка пока не предложила новых миксов");
        }
        self.items = wheel.items;
        if !fresh.is_empty() { self.source = Some(wheel.source); }
        self.revision = self.revision.wrapping_add(1);
    }
}

impl App {
    pub(super) fn request_wheel(&mut self) {
        self.load_wheel(false);
    }

    pub(super) fn refresh_wheel(&mut self) {
        if self.uid == 0 || self.view.wheel.loading { return; }
        let shake = self.view.wheel.shake.clone();
        self.view.wheel.feedback(shake.as_ref(), true);
        self.load_wheel(true);
    }

    fn load_wheel(&mut self, manual: bool) {
        if self.uid == 0 || self.view.wheel.loading { return; }
        self.view.wheel.requested = true;
        self.view.wheel.loading = true;
        self.view.wheel.failed = false;
        self.view.wheel.notice = None;
        let context = if self.player.wave.is_some() && self.current().is_some() && !self.preview_active() {
            let seeds = if self.player.wave_seeds.is_empty() {
                yandex::wave_seeds(&self.player.station)
            } else {
                self.player.wave_seeds.clone()
            };
            if seeds.is_empty() { serde_json::json!({"type": "OTHER"}) }
            else { serde_json::json!({"type": "WAVE", "data": {"seeds": seeds}}) }
        } else if self.current().is_some() {
            serde_json::json!({"type": "OTHER"})
        } else {
            serde_json::json!({"type": "EMPTY"})
        };
        let feedbacks = std::mem::take(&mut self.view.wheel.pending);
        let feedback_count = feedbacks.len();
        let auth = self.auth_rev;
        let api = self.api.clone();
        self.task(async move { api.wheel_with_context(context, feedbacks).await }, move |app, result| {
            if app.auth_rev != auth { return; }
            app.view.wheel.loading = false;
            match result {
                Ok(wheel) => {
                    app.view.wheel.accept(wheel, manual, feedback_count);
                    let viewed = &app.view.station;
                    let playing = app.player.wave.is_some().then_some(app.player.station.as_str());
                    // Dynamic mixes are owned by the new wheel, not an
                    // ever-growing list of every station the user once chose.
                    app.view.stations.retain(|(id, _)| id == "user:onyourwave" || id == viewed || playing == Some(id.as_str()));
                }
                Err(_) => {
                    eprintln!("[wheel] request_failed feedback_count={feedback_count}");
                    app.view.wheel.failed = true;
                    app.view.wheel.notice = Some("Не удалось обновить миксы. Попробуйте встряхнуть волну ещё раз.");
                }
            }
        });
    }

    pub(super) fn wave_station_choices(&self) -> impl Iterator<Item = (&str, &str)> {
        let wheel_items = &self.view.wheel.items;
        let local = self.view.stations.iter().filter(move |(id, _)| {
            id == "user:onyourwave" ||
                ((id == &self.view.station || (self.player.wave.is_some() && id == &self.player.station))
                    && !wheel_items.iter().any(|item| item.station.as_ref() == Some(id)))
        }).map(|(id, name)| (id.as_str(), name.as_str()));
        let wheel = wheel_items.iter().filter_map(|item| {
            let station = item.station.as_deref()?;
            (station != "user:onyourwave").then_some((station, item.name.as_str()))
        });
        local.chain(wheel)
    }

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
        if page == Page::Search && !self.query.trim().is_empty() {
            let query = self.query.trim().to_owned();
            let mode = self.view.by_line;
            let history = self.prefs.search_history.entry(self.uid).or_default();
            history.retain(|(m, q)| *m != mode || q.to_lowercase() != query.to_lowercase());
            history.insert(0, (mode, query));
            history.truncate(20);
            self.save_prefs();
        }
        self.load(page, title);
    }
    pub(super) fn load(&mut self, page: Page, title: &str) {
        self.load_inner(page, title, false);
    }

    pub(crate) fn reload_wave_settings(&mut self) {
        self.load_inner(Page::Wave, "Моя волна", true);
    }

    fn load_inner(&mut self, page: Page, title: &str, restart_wave: bool) {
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
        self.view.artist_details_open = false;
        self.view.queue_playlist_tracks = None;
        if let Page::Playlist(owner, kind) = self.page {
            let key = (owner, kind);
            if self.view.playlist_edits.contains(&key) && !self.loading {
                self.view.pending_tracks.insert(key, std::mem::take(&mut self.content.tracks));
            }
        }
        if !self.loading && self.error.is_empty() && keeps(&self.page) {
            let content = std::mem::take(&mut self.content);
            if self.view.visited.len() >= 24 {
                self.view.visited.retain(|page, _| !matches!(page, Page::Album(_)));
            }
            self.view.visited.insert(self.page.clone(), content);
        }
        self.page = page.clone();
        self.error.clear();
        self.filter.clear();
        self.tab = 0;
        self.content = Content {
            title: title.into(),
            ..Default::default()
        };
        self.loading = false;
        self.view.refreshing_catalog = false;
        let cache_key = if let Page::Playlist(u, k) = page {
            Some((u, k))
        } else {
            None
        };
        let artist_page = matches!(
            page,
            Page::Artist(_) | Page::ArtistTracks(_) | Page::ArtistAlbums(_)
        );
        let mut content = std::mem::take(&mut self.content);
        let mut has_cached_data = self.restore_catalog_cache(&page, &mut content);
        self.content = content;
        if let Some(mut seen) = self.view.visited.remove(&page) {
            seen.topics_loading = false;
            seen.topic_selection.clear();
            self.content = seen;
            has_cached_data = true;
        }
        if has_cached_data {
            self.view.entered = 0.;
        }
        if page == Page::Search && !self.view.by_line && self.view.mixes.is_empty() && !self.view.mixes_loading {
            self.request_mixes();
        }
        if page == Page::Search && !self.view.by_line && self.view.genre_catalog.is_empty() && !self.view.genres_loading {
            self.request_genres();
        }
        match page {
            Page::Local => {
                self.content.tracks = self.local.clone();
                return;
            }
            Page::Queue => {
                self.content.tracks = self.player.queue.clone();
                self.content.session = self.player.wave.clone();
                self.content.wave_batches = self.player.wave_batches.clone();
                return;
            }
            Page::Pinned => {
                self.content.tracks = self.view.track_pins.tracks.clone();
                return;
            }
            Page::Mix(MixTarget::AllGenres) => {
                if self.view.genre_catalog.is_empty() && !self.view.genres_loading { self.request_genres(); }
                return;
            }
            Page::Stats | Page::Settings => return,
            Page::Search if self.query.trim().is_empty() => return,
            Page::Playlist(u, k) => {
                self.content.cover = self
                    .playlists
                    .iter()
                    .find(|p| p.kind == k && p.owner_uid.unwrap_or(self.uid) == u)
                    .and_then(|p| p.cover_url.clone());
                if let Some(tracks) = self.view.pending_tracks.remove(&(u, k)) {
                    self.content.tracks = tracks;
                    return;
                }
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
        let same_wave = page == Page::Wave && self.player.wave.is_some() && self.player.station == station_id;
        let reuse_wave = same_wave && !restart_wave;
        let wave_seen = if same_wave && restart_wave {
            self.wave_known_ids()
        } else if page == Page::Wave {
            self.view.wave_recent.iter().cloned().collect()
        } else {
            Vec::new()
        };
        let wave_excluded = if page == Page::Wave { self.wave_excluded() } else { HashSet::new() };
        let auth = self.auth_rev;
        if matches!(page, Page::Home | Page::Wave) && !self.view.wheel.requested {
            self.request_wheel();
        }
        let track = self.current().cloned().unwrap_or_default();
        let source = self.prefs.text.provider;
        self.loading = !has_cached_data;
        self.view.refreshing_catalog = has_cached_data;
        let artist_rev = self.view.favourites.revision;
        let local_query = if page == Page::Search && !by_line { Some(q.clone()) } else { None };
        let callback_page = page.clone();
        self.task(
            async move {
                let mut c = Content::default();
                match page {
                    Page::Home => {
                        let (albums, neuro) = tokio::join!(api.new_releases(), api.neuro_items());
                        c.neuro = neuro.unwrap_or_default();
                        c.albums = albums.unwrap_or_default();
                    }
                    Page::Mix(target) => c.mix_sections = api.mix_sections(target).await?,
                    Page::Search => {
                        if by_line {
                            c.hits = lines::search_lyric_line(
                                q,
                                vec!["genius".into(), "netease".into()],
                            )
                            .await?;
                            return Ok(c);
                        }
                        c.search_query = q.clone();
                        let s = api.search(&q).await?;
                        c.next_tracks = Some(0);
                        c.tracks = s.tracks;
                        c.artists = s.artists;
                        c.albums = s.albums;
                        c.search_playlists = s.playlists;
                        c.search_order = s.order;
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
                        let (likes, mut lists) =
                            tokio::try_join!(api.liked_ids(uid), api.playlists(uid))?;
                        lists.retain(|p| p.owner_uid.unwrap_or(uid) == uid && p.kind > 0);
                        c.library.set_sources(&lists);
                        c.library.set_liked(&likes);
                        let kinds: Vec<_> = lists.iter().map(|p| p.kind.to_string()).collect();
                        let mut ids = likes;
                        for batch in kinds.chunks(40) {
                            for list in api.playlists_track_ids(uid, &batch.join(",")).await? {
                                c.library.add_playlist(list.kind, &list.track_ids);
                                ids.extend(list.track_ids);
                            }
                        }
                        let mut seen = HashSet::new();
                        ids.retain(|id| seen.insert(id.split(':').next().unwrap_or(id).to_owned()));
                        c.tracks = api.tracks_by_ids(&ids).await?;
                        c.library.set_artists(&c.tracks);
                    }
                    Page::Playlist(u, k) => c.tracks = api.playlist_tracks(u, k).await?,
                    Page::Artist(id) => {
                        let artist = api.artist(&id).await?;
                        c.title = artist.name;
                        c.cover = artist.cover_url;
                        c.photos = artist.covers;
                        c.bio = artist.description.unwrap_or_default();
                        c.genres = artist
                            .genres
                            .iter().cloned()
                            .take(3)
                            .collect::<Vec<_>>()
                            .join(" / ");
                        c.artist_profile = ArtistProfile {
                            links: artist.links,
                            genres: artist.genres,
                            listeners: artist.listeners,
                            likes: artist.likes,
                            tracks: artist.tracks_count,
                            albums: artist.albums_count,
                        };
                        c.albums = artist.albums;
                        c.tracks = artist.tracks;
                        c.details = [
                            artist.listeners.map(|n| format!("{n} слушателей в месяц")),
                            artist.likes.map(|n| format!("{n} лайков")),
                            artist.tracks_count.map(|n| format!("{n} треков")),
                            artist.albums_count.map(|n| format!("{n} релизов")),
                        ]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>()
                        .join("  ·  ");
                    }
                    Page::ArtistTracks(id) => c.tracks = api.artist_tracks(&id).await?,
                    Page::ArtistAlbums(id) => c.albums = api.artist_albums(&id).await?,
                    Page::Album(id) => {
                        let album = api.album(&id).await?;
                        c.title = album.title;
                        c.details = [
                            album.year.map(|year| year.to_string()),
                            album.genre,
                            Some(format!("{} треков", album.tracks.len())),
                        ]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>()
                        .join("  ·  ");
                        c.related_artists = album.artists;
                        c.tracks = album.tracks;
                        c.cover = album.cover_url;
                    }
                    Page::Similar(id) => c.tracks = api.similar_tracks(&id).await?,
                    Page::Wave => {
                        c.station = api.station_info(&station_id).await.ok();
                        if !reuse_wave {
                            c.wave_seeds = music::wave_seed_plan(&station_id, c.station.as_ref());
                            let wave = music::fetch_wave(
                                &api, &station_id, &c.wave_seeds, music::WaveRequest::New,
                                &wave_seen, &wave_excluded,
                            ).await?;
                            if let Some(batch) = wave.batch_id {
                                c.wave_batches = wave.tracks.iter()
                                    .map(|track| (track.id.clone(), batch.clone())).collect();
                            }
                            c.tracks = wave.tracks;
                            c.session = wave.radio_session_id;
                        }
                    }
                    Page::Lyrics => {
                        crate::lyrics::load(&api, &track, source, &mut c).await?;
                    }
                    _ => {}
                }
                Ok(c)
            },
            move |a, r| {
                if rev == a.rev && auth == a.auth_rev {
                    a.loading = false;
                    a.view.refreshing_catalog = false;
                    match r {
                        Ok(mut c) => {
                            if restart_wave && same_wave && a.player.station == a.view.station && a.player.wave.is_some() {
                                let station = a.view.station.clone();
                                let wave = WaveResponse {
                                    station_id: station,
                                    radio_session_id: c.session.take(),
                                    batch_id: c.wave_batches.values().next().cloned(),
                                    stale: false,
                                    tracks: std::mem::take(&mut c.tracks),
                                };
                                let seeds = std::mem::take(&mut c.wave_seeds);
                                if !a.apply_wave_settings(wave, seeds) {
                                    a.error = "Волна не нашла новых треков".into();
                                }
                            }
                            if (reuse_wave || (restart_wave && same_wave))
                                && a.player.station == a.view.station && a.player.wave.is_some()
                            {
                                c.tracks = a.player.queue.clone();
                                c.session = a.player.wave.clone();
                                c.wave_seeds = a.player.wave_seeds.clone();
                                c.wave_batches = a.player.wave_batches.clone();
                                a.auto_wave = false;
                            }
                            if local_query.is_some() {
                                c.include_local_tracks(&a.local);
                            }
                            if callback_page == Page::Collection {
                                a.accept_favourite_artists(artist_rev, &c.artists);
                                if artist_rev != a.view.favourites.revision || !a.view.favourites.pending.is_empty() {
                                    c.artists = a.view.favourites.list.clone();
                                }
                            }
                            if artist_page {
                                let snapshot = CachedArtistPage::from_content(&c);
                                if !has_cached_data || !snapshot.matches(&a.content) {
                                    snapshot.restore(&mut a.content);
                                }
                                a.warm_artwork(c.cover.into_iter().chain(c.photos), 12);
                                a.view.catalog_cache.save_artist(callback_page, snapshot);
                            } else if let Some(key) = cache_key {
                                a.view.catalog_cache.save_playlist(key, &c.tracks);
                                if (!has_cached_data || a.content.tracks != c.tracks)
                                    && !(has_cached_data && a.view.playlist_edits.contains(&key)) {
                                    a.content.tracks = c.tracks;
                                }
                            } else {
                                if c.title.is_empty() {
                                    c.title = std::mem::take(&mut a.content.title);
                                }
                                c.cover = c.cover.or(a.content.cover.take());
                                // The same tracks keep their topics, so nothing jumps.
                                let same = a.page == Page::Liked && has_cached_data
                                    && a.content.tracks == c.tracks && !a.content.topics.is_empty();
                                if !same {
                                    a.content = c;
                                    if a.page == Page::Liked {
                                        a.request_topics();
                                    }
                                }
                            }
                            if a.auto_wave {
                                a.auto_wave = false;
                                a.start(0)
                            }
                        }
                        Err(e) => {
                            if let Some(q) = local_query {
                                a.content.search_query = q;
                                a.content.include_local_tracks(&a.local);
                            }
                            a.error = e;
                        }
                    }
                }
            },
        );
    }
}

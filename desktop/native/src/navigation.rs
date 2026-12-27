use super::*;

#[derive(Default, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct ArtistProfile {
    pub links: Vec<ArtistLinkDto>,
    pub genres: Vec<String>,
    pub listeners: Option<i64>,
    pub likes: Option<i64>,
    pub tracks: Option<i64>,
    pub albums: Option<i64>,
}

#[derive(Default, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(super) struct CachedArtistPage {
    title: String,
    cover: Option<String>,
    photos: Vec<String>,
    bio: String,
    profile: ArtistProfile,
    genres: String,
    details: String,
    pub(super) tracks: Vec<TrackDto>,
    albums: Vec<AlbumBriefDto>,
}

impl CachedArtistPage {
    fn from_content(content: &Content) -> Self {
        Self {
            title: content.title.clone(),
            cover: content.cover.clone(),
            photos: content.photos.clone(),
            bio: content.bio.clone(),
            profile: content.artist_profile.clone(),
            genres: content.genres.clone(),
            details: content.details.clone(),
            tracks: content.tracks.clone(),
            albums: content.albums.clone(),
        }
    }

    fn matches(&self, content: &Content) -> bool {
        (self.title.is_empty() || self.title == content.title)
            && self.cover == content.cover
            && self.photos == content.photos
            && self.bio == content.bio
            && self.profile == content.artist_profile
            && self.genres == content.genres
            && self.details == content.details
            && self.tracks == content.tracks
            && self.albums == content.albums
    }

    fn restore(&self, content: &mut Content) {
        if !self.title.is_empty() {
            content.title.clone_from(&self.title);
        }
        content.cover.clone_from(&self.cover);
        content.photos.clone_from(&self.photos);
        content.bio.clone_from(&self.bio);
        content.artist_profile.clone_from(&self.profile);
        content.genres.clone_from(&self.genres);
        content.details.clone_from(&self.details);
        content.tracks.clone_from(&self.tracks);
        content.albums.clone_from(&self.albums);
    }
}

impl App {
    pub(super) fn remember_artist_tracks(&mut self, id: String, tracks: Vec<TrackDto>) {
        self.view.catalog_cache.save_artist(
            Page::ArtistTracks(id),
            CachedArtistPage {
                tracks,
                ..Default::default()
            },
        );
    }

    fn restore_catalog_cache(&mut self, page: &Page, content: &mut Content) -> bool {
        let cache_key = if let Page::Playlist(owner, kind) = *page {
            Some((owner, kind))
        } else {
            None
        };
        let cached_tracks = cache_key.and_then(|key| self.view.catalog_cache.playlist(key));
        if let Some(tracks) = cached_tracks {
            content.tracks = tracks.to_vec();
            true
        } else if let Some(cached) = self.view.catalog_cache.artist(page) {
            cached.restore(content);
            true
        } else if let Page::ArtistAlbums(id) = page {
            let profile = self.view.catalog_cache.artist(&Page::Artist(id.clone()));
            if let Some(profile) = profile.filter(|profile| !profile.albums.is_empty()) {
                content.albums.clone_from(&profile.albums);
                true
            } else {
                false
            }
        } else {
            false
        }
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
        self.view.artist_details_open = false;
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
        let has_cached_data = self.restore_catalog_cache(&page, &mut content);
        self.content = content;
        if has_cached_data {
            self.view.entered = 0.;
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
        self.loading = !has_cached_data;
        self.view.refreshing_catalog = has_cached_data;
        let callback_page = page.clone();
        self.task(
            async move {
                let mut c = Content::default();
                match page {
                    Page::Home => {
                        let (albums, neuro, wheel) =
                            tokio::join!(api.new_releases(), api.neuro_items(), api.wheel());
                        c.wheel = wheel.unwrap_or_default();
                        c.neuro = neuro.unwrap_or_default();
                        c.albums = if c.neuro.is_empty() && c.wheel.is_empty() {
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
                    a.view.refreshing_catalog = false;
                    match r {
                        Ok(mut c) => {
                            if artist_page {
                                let snapshot = CachedArtistPage::from_content(&c);
                                if !has_cached_data || !snapshot.matches(&a.content) {
                                    snapshot.restore(&mut a.content);
                                }
                                a.warm_artwork(c.cover.into_iter().chain(c.photos), 12);
                                a.view.catalog_cache.save_artist(callback_page, snapshot);
                            } else if let Some(key) = cache_key {
                                a.view.catalog_cache.save_playlist(key, &c.tracks);
                                if !has_cached_data || a.content.tracks != c.tracks {
                                    a.content.tracks = c.tracks;
                                }
                            } else {
                                if c.title.is_empty() {
                                    c.title = std::mem::take(&mut a.content.title);
                                }
                                c.cover = c.cover.or(a.content.cover.take());
                                a.content = c;
                            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_cache_restores_full_lists_before_refresh() {
        let ctx = Context::default();
        let (tx, rx) = mpsc::channel();
        let logo = ctx.load_texture(
            "cache",
            ColorImage::new([1, 1], Color32::WHITE),
            Default::default(),
        );
        let mut app = App::from_prefs(ctx, Prefs::default(), logo, tx, rx);
        let tracks = vec![TrackDto {
            id: "1".into(),
            title: "Трек".into(),
            ..Default::default()
        }];
        let root = tempfile::tempdir().unwrap();
        app.view.catalog_cache = catalog_cache::CatalogCache::for_account(root.path(), 3);
        let mut page = Content::default();
        assert!(!app.restore_catalog_cache(&Page::Playlist(3, 5), &mut page));
        app.view.catalog_cache.save_playlist((3, 5), &[]);
        assert!(app.restore_catalog_cache(&Page::Playlist(3, 5), &mut page));
        app.remember_artist_tracks("10".into(), tracks.clone());
        assert!(app.restore_catalog_cache(&Page::ArtistTracks("10".into()), &mut page));
        assert!(page.tracks == tracks);
        app.view.catalog_cache.save_artist(
            Page::Artist("10".into()),
            CachedArtistPage {
                albums: vec![AlbumBriefDto {
                    id: "7".into(),
                    title: "Альбом".into(),
                    artist: String::new(),
                    cover_url: None,
                    year: None,
                }],
                ..Default::default()
            },
        );
        app.view.catalog_cache = catalog_cache::CatalogCache::for_account(root.path(), 3);
        assert!(app.restore_catalog_cache(&Page::Playlist(3, 5), &mut page));
        assert!(page.tracks.is_empty());
        assert!(app.restore_catalog_cache(&Page::ArtistTracks("10".into()), &mut page));
        assert!(page.tracks == tracks);
        assert!(app.restore_catalog_cache(&Page::ArtistAlbums("10".into()), &mut page));
        assert_eq!(page.albums[0].title, "Альбом");
    }
}

use super::*;
use std::time::Instant;

/// How long an action can be taken back.
pub(crate) const DELAY: Duration = Duration::from_secs(3);

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Target {
    TrackRating(String, bool),
    ArtistFavourite(String),
    TrackPin(String),
}

#[derive(Clone)]
pub(crate) enum Artwork {
    Track(Option<String>, String),
    Artist(Option<String>, String),
    Playlist(Option<String>, String),
    Wave(String),
    #[cfg(test)]
    Generic,
}

impl Artwork {
    pub(crate) fn track(track: &TrackDto) -> Self {
        Self::Track(track.cover_url.clone(), track.title.clone())
    }

    pub(crate) fn name(&self) -> &str {
        match self {
            Self::Track(_, name) | Self::Artist(_, name) | Self::Playlist(_, name) | Self::Wave(name) => name.trim(),
            #[cfg(test)]
            Self::Generic => "",
        }
    }

    pub(crate) fn with_name(self, name: String) -> Self {
        match self {
            Self::Track(cover, _) => Self::Track(cover, name),
            Self::Artist(cover, _) => Self::Artist(cover, name),
            Self::Playlist(cover, _) => Self::Playlist(cover, name),
            Self::Wave(_) => Self::Wave(name),
            #[cfg(test)]
            Self::Generic => Self::Generic,
        }
    }

    pub(crate) fn cover(&self) -> Option<&str> {
        match self {
            Self::Track(cover, _) | Self::Artist(cover, _) | Self::Playlist(cover, _) => cover.as_deref(),
            _ => None,
        }
    }
}

pub(crate) struct Pending {
    pub artwork: Artwork,
    target: Option<Target>,
    pub key: u64,
    pub label: String,
    pub wave_rev: Option<u64>,
    pub deadline: Instant,
    finish: Box<dyn FnOnce(&mut App, bool) + Send>,
}

impl App {
    // Keep the future unpolled until the user can no longer cancel it.
    pub(crate) fn mutation<T: Send + 'static>(
        &mut self,
        label: impl Into<String>,
        artwork: Artwork,
        rollback: impl FnOnce(&mut App) + Send + 'static,
        request: impl std::future::Future<Output = Result<T, String>> + Send + 'static,
        apply: impl FnOnce(&mut App, Result<T, String>) + Send + 'static,
    ) {
        self.mutation_inner(None, label, artwork, rollback, request, apply);
    }

    pub(crate) fn reversible_mutation<T: Send + 'static>(
        &mut self,
        target: Target,
        label: impl Into<String>,
        artwork: Artwork,
        rollback: impl FnOnce(&mut App) + Send + 'static,
        request: impl std::future::Future<Output = Result<T, String>> + Send + 'static,
        apply: impl FnOnce(&mut App, Result<T, String>) + Send + 'static,
    ) {
        self.mutation_inner(Some(target), label, artwork, rollback, request, apply);
    }

    /// Cancel only an explicitly reversible action that has not been sent yet.
    pub(crate) fn cancel_mutation(&mut self, target: &Target) -> bool {
        let Some(index) = self.view.pending_actions.iter()
            .position(|action| action.target.as_ref() == Some(target)) else { return false; };
        self.finish_action(index, false);
        true
    }

    fn mutation_inner<T: Send + 'static>(
        &mut self,
        target: Option<Target>,
        label: impl Into<String>,
        artwork: Artwork,
        rollback: impl FnOnce(&mut App) + Send + 'static,
        request: impl std::future::Future<Output = Result<T, String>> + Send + 'static,
        apply: impl FnOnce(&mut App, Result<T, String>) + Send + 'static,
    ) {
        let auth = self.auth_rev;
        let finish = move |app: &mut App, send: bool| {
            if app.auth_rev != auth { return; }
            if !send {
                rollback(app);
                return;
            }
            app.task(request, move |app, result| {
                if app.auth_rev == auth {
                    if result.is_err() {
                        rollback(app);
                    }
                    apply(app, result);
                }
            });
        };
        if !self.prefs.undo_actions {
            finish(self, true);
            return;
        }
        let delay = DELAY;
        static KEYS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let key = KEYS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.view.pending_actions.push(Pending {
            target,
            artwork,
            key,
            label: label.into(),
            wave_rev: None,
            deadline: Instant::now() + delay,
            finish: Box::new(finish),
        });
        self.ctx.request_repaint_after(delay);
    }

    pub(crate) fn playlist_undo_artwork(&self, owner: i64, kind: i64) -> Artwork {
        let playlist = self.playlists.iter().find(|playlist| {
            playlist.kind == kind && playlist.owner_uid.unwrap_or(owner) == owner
        });
        let current = self.page == Page::Playlist(owner, kind);
        let cover = current.then(|| self.content.cover.clone()).flatten()
            .or_else(|| playlist.and_then(|playlist| playlist.cover_url.clone()));
        let title = if current && !self.content.title.trim().is_empty() {
            self.content.title.clone()
        } else {
            playlist.map(|playlist| playlist.title.clone()).unwrap_or_default()
        };
        Artwork::Playlist(cover, title)
    }
    pub(crate) fn send_due_actions(&mut self, now: Instant) {
        while self
            .view
            .pending_actions
            .first()
            .is_some_and(|action| action.deadline <= now)
        {
            self.finish_action(0, true);
        }
    }

    pub(crate) fn finish_action(&mut self, index: usize, send: bool) {
        let action = self.view.pending_actions.remove(index);
        (action.finish)(self, send);
        self.ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn client() -> App {
        let ctx = Context::default();
        let logo = ctx.load_texture(
            "test",
            ColorImage::new([1, 1], Color32::WHITE),
            Default::default(),
        );
        let (tx, rx) = mpsc::channel();
        let mut app = App::from_prefs(ctx, Prefs::default(), logo, tx, rx);
        app.uid = 1;
        app
    }

    #[test]
    fn cancel_restores_only_selected_track_without_runtime() {
        let mut app = client();
        app.liked.insert("42:7".into());
        let before = Instant::now();
        app.rate("42".into(), true);
        app.rate("51".into(), false);
        assert!(app.is_disliked("42"));
        assert!(!app.liked.contains("42:7"));
        assert_eq!(app.view.pending_actions.len(), 2);
        assert!(app.view.pending_actions[0].deadline >= before + Duration::from_secs(3));
        app.rate("42:7".into(), true);
        assert_eq!(app.view.pending_actions.len(), 1);
        assert!(!app.is_disliked("42"));
        assert!(app.liked.contains("42:7"));
        assert!(app.liked.contains("51"));
        assert!(!app.view.rating_pending.contains("42"));
    }

    #[test]
    fn rapid_rating_toggles_keep_only_final_intent() {
        let mut app = client();
        app.rate("42".into(), false);
        assert!(app.liked.contains("42"));
        app.rate("42".into(), false);
        assert!(app.view.pending_actions.is_empty());
        assert!(app.liked.is_empty());
        app.rate("42".into(), false);
        app.rate("42".into(), true);
        assert_eq!(app.view.pending_actions.len(), 1);
        assert!(app.is_disliked("42"));
        assert!(app.liked.is_empty());
        app.rate("42".into(), true);
        assert!(app.view.pending_actions.is_empty());
        assert!(!app.is_disliked("42"));
        assert!(app.view.rating_pending.is_empty());
        app.rate("42".into(), false);
        assert_eq!(app.view.pending_actions.len(), 1);
        assert!(app.liked.contains("42"));
    }

    #[test]
    fn undo_restores_removed_row_and_releases_lock() {
        let mut app = client();
        app.page = Page::Liked;
        app.content.tracks = ["1", "2", "3"]
            .map(|id| TrackDto {
                id: id.into(),
                ..Default::default()
            })
            .to_vec();
        app.liked.insert("2".into());
        app.rate("2".into(), false);
        assert_eq!(app.content.tracks.len(), 2);
        app.finish_action(0, false);
        assert_eq!(app.content.tracks[1].id, "2");
        assert!(app.view.rating_pending.is_empty());
    }

    #[test]
    fn artist_like_and_unlike_are_reversible_without_server_writes() {
        let mut app = client();
        let artist = ArtistDto {
            id: "17".into(),
            name: "Север".into(),
            cover_url: None,
        };
        app.accept_favourite_artists(0, &[]);
        app.toggle_artist(artist.clone());
        app.toggle_artist(artist.clone());
        assert!(app.view.pending_actions.is_empty());
        assert!(app.view.favourites.list.is_empty());
        app.toggle_artist(artist.clone());
        assert_eq!(app.view.pending_actions.len(), 1);
        assert_eq!(app.view.favourites.list.len(), 1);
        app.finish_action(0, false);
        assert!(app.view.favourites.list.is_empty());
        app.accept_favourite_artists(app.view.favourites.revision, &[artist.clone()]);
        app.toggle_artist(artist.clone());
        assert!(app.view.favourites.list.is_empty());
        app.finish_action(0, false);
        assert!(app.view.favourites.pending.is_empty());
        assert!(app.view.favourites.list == vec![artist]);
    }

    #[test]
    fn synchronized_pin_is_immediate_and_reversible() {
        let mut app = client();
        app.prefs.sync_pins = true;
        app.view.track_pins.ready = true;
        app.toggle_track_pin(TrackDto {
            id: "5".into(),
            ..Default::default()
        });
        assert_eq!(app.view.track_pins.tracks[0].id, "5");
        app.toggle_track_pin(TrackDto { id: "5".into(), ..Default::default() });
        assert!(app.view.pending_actions.is_empty());
        assert!(app.view.track_pins.tracks.is_empty());
        assert!(!app.view.track_pins.loading);
    }

    #[tokio::test]
    async fn sends_once_at_deadline() {
        let mut app = client();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        app.mutation(
            "test",
            Artwork::Generic,
            |_| panic!("unexpected rollback"),
            async move {
                tx.send(()).unwrap();
                Ok(())
            },
            |_, _| {},
        );
        let deadline = app.view.pending_actions[0].deadline;
        app.send_due_actions(deadline - Duration::from_millis(1));
        tokio::task::yield_now().await;
        assert!(rx.try_recv().is_err());
        app.send_due_actions(deadline);
        app.send_due_actions(deadline + Duration::from_secs(1));
        assert!(app.view.pending_actions.is_empty());
        assert_eq!(rx.recv().await, Some(()));
        assert_eq!(rx.recv().await, None);
    }

    #[tokio::test]
    async fn failed_request_rolls_back_with_or_without_delay() {
        for delay in [true, false] {
            let mut app = client();
            app.prefs.undo_actions = delay;
            app.mutation(
                "test",
            Artwork::Generic,
                |a| a.busy = false,
                async { Err::<(), _>("offline".into()) },
                |a, result| a.error = result.unwrap_err(),
            );
            app.busy = true;
            if delay {
                app.finish_action(0, true);
            }
            assert!(app.view.pending_actions.is_empty());
            tokio::task::yield_now().await;
            let update = app.rx.try_recv().unwrap();
            update(&mut app);
            assert!(!app.busy);
            assert_eq!(app.error, "offline");
        }
    }
}

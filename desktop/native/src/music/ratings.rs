use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Rating {
    None,
    Liked,
    Disliked,
}

#[derive(Clone)]
struct RatingSnapshot {
    liked: Vec<String>,
    disliked: bool,
}

impl RatingSnapshot {
    fn state(&self) -> Rating {
        if self.disliked {
            Rating::Disliked
        } else if self.liked.is_empty() {
            Rating::None
        } else {
            Rating::Liked
        }
    }

    fn from_state(id: &str, state: Rating) -> Self {
        Self {
            liked: if state == Rating::Liked { vec![id.to_owned()] } else { Vec::new() },
            disliked: state == Rating::Disliked,
        }
    }
}

pub(crate) struct RatingIntent {
    id: String,
    artwork: undo::Artwork,
    desired: Rating,
    dislike_button: bool,
    serial: u64,
    advance: bool,
    ensure: bool,
    wave: Option<(String, Option<String>)>,
}

pub(crate) struct RatingRow {
    index: usize,
    track: TrackDto,
}

impl App {
    pub(crate) fn is_disliked(&self, id: &str) -> bool {
        self.disliked.contains(rating_key(id))
    }

    pub fn rate(&mut self, id: String, dislike: bool) {
        let mut title = String::new();
        let mut cover = None;
        for track in self.current().into_iter()
            .chain(self.content.tracks.iter())
            .chain(self.player.queue.iter())
            .chain(self.view.track_pins.tracks.iter())
            .chain(self.view.rating_rows.values().map(|row| &row.track))
            .filter(|track| rating_key(&track.id) == rating_key(&id))
        {
            if title.trim().is_empty() { title.clone_from(&track.title); }
            if cover.is_none() { cover.clone_from(&track.cover_url); }
            if !title.trim().is_empty() && cover.is_some() { break; }
        }
        self.rate_track(id, dislike, false, false, undo::Artwork::Track(cover, title));
    }

    pub(crate) fn rate_item(&mut self, track: &TrackDto, dislike: bool) {
        self.rate_track(track.id.clone(), dislike, false, false, undo::Artwork::track(track));
    }

    pub(crate) fn dislike_current(&mut self) {
        if let Some((id, artwork)) = self.current().map(|track| (track.id.clone(), undo::Artwork::track(track))) {
            self.rate_track(id, true, true, false, artwork);
        }
    }
    fn rating_snapshot(&self, id: &str) -> RatingSnapshot {
        let key = rating_key(id);
        RatingSnapshot {
            liked: self.liked.iter().filter(|entry| rating_key(entry) == key).cloned().collect(),
            disliked: self.is_disliked(id),
        }
    }

    fn display_rating(&mut self, id: &str, snapshot: &RatingSnapshot) {
        let key = rating_key(id);
        self.rating_rev += 1;
        self.liked.retain(|entry| rating_key(entry) != key);
        self.liked.extend(snapshot.liked.iter().cloned());
        if snapshot.disliked {
            self.disliked.insert(key.into());
        } else {
            self.disliked.remove(key);
        }
        self.content.library.set_track_liked(id, !snapshot.liked.is_empty());

        let visible = match self.page {
            Page::Liked => !snapshot.liked.is_empty(),
            Page::Disliked => snapshot.disliked,
            _ => return,
        };
        let row_key = (key.to_owned(), self.page.clone());
        let index = self.content.tracks.iter().position(|track| rating_key(&track.id) == key);
        if !visible {
            if let Some(index) = index {
                let track = self.content.tracks.remove(index);
                self.view.rating_rows.entry(row_key).or_insert(RatingRow { index, track });
            }
        } else if index.is_none() {
            if let Some(row) = self.view.rating_rows.remove(&row_key) {
                self.content.tracks.insert(row.index.min(self.content.tracks.len()), row.track);
            }
        }
    }

    fn clear_rating_rows(&mut self, key: &str) {
        self.view.rating_rows.retain(|(id, _), _| id != key);
    }

    fn rate_track(&mut self, id: String, dislike: bool, advance: bool, ensure: bool, artwork: undo::Artwork) {
        if self.uid == 0 || id.is_empty() || id.starts_with("local:") || id.starts_with("neuro:") {
            return;
        }
        let current = self.rating_snapshot(&id).state();
        let pressed = if dislike { Rating::Disliked } else { Rating::Liked };
        let desired = if !ensure && current == pressed { Rating::None } else { pressed };
        let advance = advance && desired == Rating::Disliked;
        let wave = if advance {
            self.wave_origin(&id)
        } else {
            None
        };
        let key = rating_key(&id).to_owned();
        let intent = RatingIntent { id, artwork, desired, dislike_button: dislike, serial: self.player.serial, advance, ensure, wave };

        // Read the new intent from the displayed state *before* undoing the
        // old action. Like -> dislike is not the same as like -> unlike.
        if self.view.rating_pending.contains(&key) {
            if ensure && current == desired {
                if advance {
                    self.next(false);
                }
                return;
            }
            if self.cancel_mutation(&undo::Target::TrackRating(key.clone(), dislike)) {
                return;
            }
            if !self.cancel_mutation(&undo::Target::TrackRating(key.clone(), !dislike)) {
                // Already sent: keep exactly one latest intent, display it
                // immediately, and serialize its request after the first.
                let snapshot = RatingSnapshot::from_state(&intent.id, desired);
                self.display_rating(&intent.id, &snapshot);
                self.view.rating_queued.insert(key, intent);
                return;
            }
        }
        self.begin_rating(intent, None);
    }

    fn begin_rating(&mut self, intent: RatingIntent, uncertain: Option<Rating>) {
        let id = intent.id.clone();
        let key = rating_key(&id).to_owned();
        let before = self.rating_snapshot(&id);
        let desired = intent.desired;
        if before.state() == desired && uncertain.is_none() {
            self.clear_rating_rows(&key);
            self.finish_rating_action(intent, false);
            return;
        }

        let after = RatingSnapshot::from_state(&id, desired);
        let uid = self.uid;
        let api = self.api.clone();
        self.view.rating_pending.insert(key.clone());
        let message = match desired {
            Rating::Liked => "Лайк поставлен",
            Rating::Disliked => "Дизлайк поставлен",
            Rating::None if before.disliked || uncertain == Some(Rating::Disliked) => "Дизлайк снят",
            Rating::None => "Лайк снят",
        };
        let remove_like = !before.liked.is_empty() || uncertain == Some(Rating::Liked);
        let remove_dislike = before.disliked || uncertain == Some(Rating::Disliked);
        self.display_rating(&id, &after);
        let rollback_id = id.clone();
        let rollback_key = key.clone();
        let request_id = id.clone();
        self.reversible_mutation(
            undo::Target::TrackRating(key.clone(), intent.dislike_button),
            message,
            intent.artwork.clone(),
            move |app| {
                app.view.rating_pending.remove(&rollback_key);
                app.display_rating(&rollback_id, &before);
                if !app.view.rating_queued.contains_key(&rollback_key) {
                    app.clear_rating_rows(&rollback_key);
                }
            },
            async move {
                match desired {
                    Rating::Liked => { api.set_like(uid, &request_id, false, false).await?; }
                    Rating::Disliked => { api.set_like(uid, &request_id, true, false).await?; }
                    Rating::None => {
                        if remove_like { api.set_like(uid, &request_id, false, true).await?; }
                        if remove_dislike { api.set_like(uid, &request_id, true, true).await?; }
                    }
                }
                Ok(())
            },
            move |app, result| {
                app.view.rating_pending.remove(&key);
                let latest = app.view.rating_queued.remove(&key);
                if result.is_ok() {
                    // Establish the acknowledged state before reconciling the
                    // latest intent. Nothing is rendered between these steps.
                    app.display_rating(&id, &after);
                }
                if let Some(latest) = latest {
                    // A transport failure can mean the server updated the
                    // rating before the response was lost. Send a compensating
                    // idempotent request for the final state in that case.
                    if result.is_ok() && latest.desired == desired {
                        app.clear_rating_rows(&key);
                        app.finish_rating_action(latest, true);
                    } else {
                        app.begin_rating(latest, result.is_err().then_some(desired));
                    }
                    return;
                }
                app.clear_rating_rows(&key);
                match result {
                    Ok(()) => app.finish_rating_action(intent, true),
                    Err(error) => {
                        app.error = error;
                        if intent.ensure && intent.advance && app.player.serial == intent.serial {
                            app.next(false);
                        }
                    }
                }
            },
        );
    }

    fn finish_rating_action(&mut self, intent: RatingIntent, changed: bool) {
        let id = intent.id;
        let key = rating_key(&id);
        let missing = !self.content.tracks.iter().any(|track| rating_key(&track.id) == key);
        if changed && missing && self.view.rating_pending.is_empty()
            && matches!((&self.page, intent.desired),
                (Page::Liked, Rating::Liked) | (Page::Disliked, Rating::Disliked))
        {
            let page = self.page.clone();
            let title = self.content.title.clone();
            self.load(page, &title);
        }
        if intent.advance && self.is_disliked(&id) {
            if changed {
                if let Some((session, batch)) = intent.wave {
                    self.queue_wave_feedback(session, batch, "dislike", Some(id), None, None);
                }
            }
            if self.player.serial == intent.serial {
                self.next(false);
            }
        }
    }

    pub(crate) fn request_ai_mark(&mut self, track: &TrackDto) {
        if slopless::cached(track).is_some() || self.player.ai_attempted.contains(&track.id)
            || self.player.ai_pending.len() >= 4 || self.player.ai_pending.contains(&track.id) { return; }
        let track = track.clone();
        let id = track.id.clone();
        self.player.ai_pending.insert(id.clone());
        let api = self.api.clone();
        let auth = self.auth_rev;
        self.task(async move { slopless::check(&api, &track).await }, move |a, _| {
            if a.auth_rev != auth { return; }
            a.player.ai_pending.remove(&id);
            if a.player.ai_attempted.len() >= 4096 { a.player.ai_attempted.clear(); }
            a.player.ai_attempted.insert(id);
        });
    }

    pub(crate) fn tick_ai(&mut self) {
        let Some(track) = self.current().cloned() else { return; };
        self.request_ai_mark(&track);
        if self.prefs.ai_action == preferences::AiAction::None || self.together.guest() || !self.playing()
            || !slopless::is_ai(&track) || !self.player.ai_handled.insert(track.id.clone()) { return; }
        match self.prefs.ai_action {
            preferences::AiAction::None => {}
            preferences::AiAction::Skip => self.next(false),
            preferences::AiAction::Dislike => self.rate_track(track.id.clone(), true, true, true, undo::Artwork::track(&track)),
        }
    }
}

pub(crate) fn rating_key(id: &str) -> &str {
    id.split(':').next().unwrap_or(id)
}

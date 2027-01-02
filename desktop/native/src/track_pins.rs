use crate::{App, Page, TrackDto};

#[derive(Default)]
pub(crate) struct TrackPins {
    pub tracks: Vec<TrackDto>,
    pub loading: bool,
    pub error: Option<String>,
    pub ready: bool,
    generation: u64,
    changing: Option<String>,
    queued: Option<(TrackDto, bool)>,
    pub dirty: bool,
}

impl App {
    pub(crate) fn load_track_pins(&mut self) {
        if let Some(id) = self.view.track_pins.changing.clone() {
            self.cancel_mutation(&crate::undo::Target::TrackPin(id));
        }
        let pins = &mut self.view.track_pins;
        pins.generation += 1;
        pins.loading = false;
        pins.changing = None;
        pins.queued = None;
        pins.ready = !self.prefs.sync_pins;
        pins.error = None;
        pins.tracks = self
            .prefs
            .pinned_tracks
            .get(&self.uid)
            .cloned()
            .unwrap_or_default();
        if self.prefs.sync_pins {
            pins.tracks.clear();
            self.request_track_pins();
        }
    }

    pub(crate) fn toggle_track_pin(&mut self, track: TrackDto) {
        if self.uid == 0 || !self.view.track_pins.ready || track.id.is_empty()
            || track.id.starts_with("local:")
        {
            return;
        }
        let position = self.view.track_pins.tracks.iter().position(|pin| pin.id == track.id);
        if self.prefs.sync_pins {
            let add = position.is_none();
            if self.view.track_pins.loading {
                if self.view.track_pins.changing.as_deref() != Some(track.id.as_str()) {
                    return;
                }
                if self.cancel_mutation(&crate::undo::Target::TrackPin(track.id.clone())) {
                    return;
                }
                let pins = &mut self.view.track_pins;
                Self::display_track_pin(pins, track.clone(), add);
                pins.queued = Some((track, add));
                return;
            }
            self.set_synced_track_pin(track, add, false);
            return;
        }
        let pins = &mut self.view.track_pins;
        let mut next = pins.tracks.clone();
        if let Some(position) = position {
            next.remove(position);
        } else {
            next.insert(0, track);
        }
        let previous = self.prefs.pinned_tracks.insert(self.uid, next.clone());
        let result = self.try_save_prefs();
        let pins = &mut self.view.track_pins;
        match result {
            Ok(()) => {
                pins.tracks = next;
                pins.dirty = true;
                pins.error = None;
            }
            Err(error) => {
                if let Some(previous) = previous {
                    self.prefs.pinned_tracks.insert(self.uid, previous);
                } else {
                    self.prefs.pinned_tracks.remove(&self.uid);
                }
                pins.error = Some(format!("Не удалось сохранить закрепления: {error}"));
                self.error = pins.error.clone().unwrap_or_default();
            }
        }
        self.ctx.request_repaint();
    }

    fn display_track_pin(pins: &mut TrackPins, track: TrackDto, add: bool) {
        pins.tracks.retain(|pin| pin.id != track.id);
        if add {
            pins.tracks.insert(0, track);
        }
        pins.dirty = true;
    }

    fn set_synced_track_pin(&mut self, track: TrackDto, add: bool, force: bool) {
        let pins = &mut self.view.track_pins;
        if !force && pins.tracks.iter().any(|pin| pin.id == track.id) == add {
            return;
        }
        let previous = pins.tracks.clone();
        let change = (track.id.clone(), track.album_id.clone().unwrap_or_default(), add);
        let id = track.id.clone();
        let cover = track.cover_url.clone().or_else(|| pins.tracks.iter().find(|pin| pin.id == id).and_then(|pin| pin.cover_url.clone()));
        let title = if track.title.trim().is_empty() { pins.tracks.iter().find(|pin| pin.id == id).map(|pin| pin.title.clone()).unwrap_or_default() } else { track.title.clone() };
        Self::display_track_pin(pins, track, add);
        pins.loading = true;
        pins.changing = Some(id.clone());
        let generation = pins.generation;
        let api = self.api.clone();
        let uid = self.uid;
        self.reversible_mutation(
            crate::undo::Target::TrackPin(id),
            if add { "Трек закреплён" } else { "Трек откреплён" },
            crate::undo::Artwork::Track(cover, title),
            move |app| {
                let pins = &mut app.view.track_pins;
                if pins.generation == generation {
                    pins.tracks = previous;
                    pins.loading = false;
                    pins.changing = None;
                    pins.dirty = true;
                }
            },
            async move { api.pinned_tracks(uid, Some(change)).await },
            move |app, result| {
                let pins = &mut app.view.track_pins;
                if pins.generation != generation {
                    return;
                }
                pins.loading = false;
                pins.changing = None;
                let latest = pins.queued.take();
                match result {
                    Ok(tracks) => {
                        pins.tracks = tracks;
                        pins.dirty = true;
                        pins.error = None;
                        if let Some((track, add)) = latest {
                            app.set_synced_track_pin(track, add, false);
                        }
                    }
                    Err(error) => {
                        if let Some((track, add)) = latest {
                            app.set_synced_track_pin(track, add, true);
                        } else {
                            app.error = error;
                        }
                    }
                }
            },
        );
    }

    pub(crate) fn request_track_pins(&mut self) {
        if !self.prefs.sync_pins || self.uid == 0 || self.view.track_pins.loading {
            return;
        }
        let api = self.api.clone();
        let uid = self.uid;
        let auth = self.auth_rev;
        let pins = &mut self.view.track_pins;
        let generation = pins.generation;
        pins.loading = true;
        pins.error = None;
        self.task(
            async move { api.pinned_tracks(uid, None).await },
            move |app, result| {
                let pins = &mut app.view.track_pins;
                if app.auth_rev == auth && pins.generation == generation {
                    pins.loading = false;
                    match result {
                        Ok(tracks) => {
                            pins.tracks = tracks;
                            pins.ready = true;
                            pins.dirty = true;
                        }
                        Err(error) => pins.error = Some(error),
                    }
                }
            },
        );
    }

    pub(crate) fn apply_track_pins(&mut self) {
        let pins = &mut self.view.track_pins;
        if std::mem::take(&mut pins.dirty) && self.page == Page::Pinned {
            self.content.tracks = pins.tracks.clone();
        }
    }
}

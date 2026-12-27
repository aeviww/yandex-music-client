use super::RoomInfo;
use super::{fallback, mp3::SharedMp3};
use crate::{App, Page, TrackDto};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::time::{Duration, Instant};

const QUEUE_LIMIT: usize = 120;
const SYNC_BUDGET: usize = 40 * 1024;
const DRIFT_MS: i64 = 1200;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Playback {
    kind: String,
    track_id: Option<String>,
    position_ms: i64,
    paused: bool,
    updated_at: i64,
    #[serde(default)]
    track: Option<TrackDto>,
    #[serde(default)]
    queue: Vec<TrackDto>,
    #[serde(default)]
    index: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    shared_mp3: Option<SharedMp3>,
}

pub(super) struct Sent {
    at: Instant,
    full: Instant,
    serial: u64,
    paused: bool,
    position: i64,
    count: usize,
}

pub(super) fn catalog_id(id: &str) -> bool {
    id.len() <= 64
        && id.split(':').count() <= 2
        && id
            .split(':')
            .all(|part| !part.is_empty() && part.bytes().all(|c| c.is_ascii_digit()))
}

fn clock_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

impl Playback {
    fn position(&self) -> i64 {
        let lag = if self.paused {
            0
        } else {
            clock_ms().saturating_sub(self.updated_at).clamp(0, 5_000)
        };
        // Bound the offset even if the remote client has no duration or an inaccurate clock.
        self.position_ms.saturating_add(lag).clamp(0, 86_400_000)
    }

    fn select(&mut self, id: &str) -> Option<usize> {
        let mut index = self.index;
        let mut position = 0;
        self.queue.retain(|track| {
            let keep = catalog_id(&track.id);
            if position < self.index && !keep {
                index -= 1;
            }
            position += 1;
            keep
        });
        if self.queue.get(index).is_some_and(|track| track.id == id) {
            return Some(index);
        }
        if let Some(index) = self.queue.iter().position(|track| track.id == id) {
            return Some(index);
        }
        if let Some(track) = self.track.take().filter(|track| track.id == id) {
            self.queue = vec![track];
            return Some(0);
        }
        None
    }
}

impl App {
    pub(crate) fn update_together(&mut self) {
        let events: Vec<_> = self
            .together
            .events
            .as_ref()
            .map(|rx| rx.try_iter().take(256).collect())
            .unwrap_or_default();
        let mut latest = None;
        for event in events {
            match event.kind {
                "together://log" => {
                    if let Some(text) = event.payload["text"].as_str() {
                        let scope = event.payload["scope"].as_str().unwrap_or("комната");
                        if self.together.logs.len() == 80 {
                            self.together.logs.pop_front();
                        }
                        self.together.logs.push_back(format!(
                            "{scope} · {}",
                            text.chars().take(300).collect::<String>()
                        ));
                    }
                }
                "together://closed" | "together://relay-closed" => {
                    self.leave_together();
                    self.together.error = event.payload["reason"].as_str().map(str::to_owned);
                    return;
                }
                "together://joined" | "together://relay-joined" => self.together.sent = None,
                "together://message" | "together://relay-message" => {
                    if let Some(room) = self.together.room().filter(|room| room.connected) {
                        let from = event.payload["from"].as_u64();
                        let payload = &event.payload["payload"];
                        match payload["kind"].as_str() {
                            Some("state") if !room.is_host && from == Some(room.host) => {
                                latest = serde_json::from_value(payload.clone())
                                    .ok()
                                    .map(|state| (room.host, state));
                            }
                            Some("media-request" | "media-ready") => {
                                if let Some(from) = from {
                                    self.on_fallback_message(from, &room, payload);
                                }
                            }
                            Some("ready") if room.is_host => {
                                if let Some(id) =
                                    from.filter(|id| room.peers.iter().any(|peer| peer.id == *id))
                                {
                                    if payload["ready"] == true {
                                        self.together.waiting.remove(&id);
                                    } else {
                                        self.together.waiting.insert(id);
                                    }
                                }
                            }
                            Some("handoff")
                                if !room.is_host
                                    && room.lan_port.is_some()
                                    && from == Some(room.host) =>
                            {
                                if let (Some(to), Some(ip), Some(port)) = (
                                    payload["to"].as_u64(),
                                    payload["address"]
                                        .as_str()
                                        .and_then(|ip| ip.parse::<std::net::IpAddr>().ok()),
                                    payload["port"]
                                        .as_u64()
                                        .and_then(|n| u16::try_from(n).ok())
                                        .filter(|p| *p != 0),
                                ) {
                                    if room.peers.iter().any(|peer| peer.id == to) {
                                        self.follow_handoff(
                                            room.self_id == to,
                                            ip.to_string(),
                                            port,
                                        );
                                        return;
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        let Some(room) = self.together.room().filter(|room| room.connected) else {
            return;
        };
        self.together.connecting = false;
        self.together.fallback.cancel_stale_upload(
            self.player.serial,
            (room.is_host && self.prefs.together.share_local_mp3 && !self.prefs.folder.is_empty())
                .then_some(self.prefs.folder.as_str()),
        );
        if room.is_host {
            self.broadcast_playback(&room);
            self.together
                .waiting
                .retain(|id| room.peers.iter().any(|p| p.id == *id));
        } else {
            if let Some((_, state)) = latest.filter(|(host, _)| *host == room.host) {
                self.apply_playback(state);
            }
            if let Some(track) = self
                .current()
                .filter(|track| self.together.mp3.expects(&track.id))
            {
                let ready = !self.player.loading && self.player.sink.is_some();
                let next = (track.id.clone(), ready);
                if self.together.ready.as_ref() != Some(&next)
                    && self
                        .together
                        .send(json!({"kind":"ready", "trackId":next.0, "ready":ready}))
                        .is_ok()
                {
                    self.together.ready = Some(next);
                }
            }
        }
        self.ctx.request_repaint_after(Duration::from_millis(100));
    }

    fn broadcast_playback(&mut self, room: &RoomInfo) {
        if room.peers.len() < 2 {
            return;
        }
        let now = Instant::now();
        let paused = !self.playing();
        let position = self.pos();
        let serial = self.player.serial;
        let count = self.player.queue.len();
        let mut full = true;
        if let Some(last) = &self.together.sent {
            let jump = position.abs_diff(if last.paused {
                last.position
            } else {
                last.position + last.at.elapsed().as_millis() as i64
            });
            let changed = last.serial != serial || last.paused != paused || last.count != count;
            if !changed && jump < 1_500 && last.at.elapsed() < Duration::from_secs(1) {
                return;
            }
            full = changed || last.full.elapsed() >= Duration::from_secs(5);
        }
        let track = self.current().and_then(|current| {
            if catalog_id(&current.id) {
                Some(current.clone())
            } else if room.lan_port.is_none()
                && self.prefs.together.share_local_mp3
                && !self.prefs.folder.is_empty()
                && current
                    .id
                    .strip_prefix("local:")
                    .and_then(|path| std::path::Path::new(path).extension())
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("mp3"))
            {
                Some(TrackDto {
                    id: fallback::local_alias(serial),
                    title: current.title.clone(),
                    duration_ms: current.duration_ms,
                    available: true,
                    ..Default::default()
                })
            } else {
                None
            }
        });
        let shared_mp3 = self
            .current()
            .filter(|_| room.lan_port.is_none())
            .and_then(|track| {
                self.together.mp3.shared(&track.id).or_else(|| {
                    self.together
                        .fallback
                        .transferred_local(&track.id, &track.title)
                })
            });
        let mut state = Playback {
            kind: "state".into(),
            track_id: track.as_ref().map(|track| track.id.clone()),
            position_ms: position,
            paused: paused || (track.is_none() && shared_mp3.is_none()),
            updated_at: clock_ms(),
            track,
            queue: Vec::new(),
            index: 0,
            shared_mp3,
        };
        if full && state.track_id.as_deref().is_some_and(catalog_id) {
            let catalog: Vec<_> = self
                .player
                .queue
                .iter()
                .filter(|t| catalog_id(&t.id))
                .collect();
            let current = self.player.queue[..self.player.index]
                .iter()
                .filter(|t| catalog_id(&t.id))
                .count();
            let mut size = QUEUE_LIMIT.min(catalog.len());
            while size > 0 {
                let start = current.saturating_sub(size / 2).min(catalog.len() - size);
                state.queue = catalog[start..start + size]
                    .iter()
                    .map(|track| (*track).clone())
                    .collect();
                state.index = current - start;
                if serde_json::to_vec(&state).is_ok_and(|bytes| bytes.len() <= SYNC_BUDGET) {
                    break;
                }
                state.queue.clear();
                state.index = 0;
                size /= 2;
            }
        }
        if let Ok(value) = serde_json::to_value(state) {
            if let Err(error) = self.together.send(value) {
                self.together.error = Some(error);
            }
        }
        let last_full = self
            .together
            .sent
            .as_ref()
            .map(|last| last.full)
            .unwrap_or(now);
        self.together.sent = Some(Sent {
            at: now,
            full: if full { now } else { last_full },
            serial,
            paused,
            position,
            count,
        });
    }

    fn apply_playback(&mut self, mut state: Playback) {
        if let Some(shared) = state.shared_mp3.take() {
            self.together.fallback.clear_target();
            self.apply_shared_mp3(shared, state.position(), state.paused);
            return;
        }
        self.together.mp3.cancel_download();
        let Some(id) = state
            .track_id
            .clone()
            .filter(|id| catalog_id(id) || fallback::is_local_alias(id))
        else {
            self.together.fallback.clear_target();
            if let Some(sink) = &self.player.sink {
                sink.pause();
            }
            if self.player.loading {
                self.player.serial += 1;
                self.player.loading = false;
            }
            self.together.lookup = None;
            return;
        };
        if self.uid == 0
            && !self
                .together
                .room()
                .is_some_and(|room| room.lan_port.is_none())
        {
            self.together.error = Some("Войди в Яндекс Музыку, чтобы слушать треки комнаты".into());
            return;
        }
        if self
            .together
            .lookup
            .as_ref()
            .is_some_and(|pending| pending != &id)
        {
            self.together.lookup = None;
        }
        let position = state.position();
        let waiting_for_mp3 = self.follow_fallback(&id, position, state.paused);
        let index = state.select(&id);
        if waiting_for_mp3 {
            if let Some(index) = index.filter(|_| state.queue.len() > 1) {
                self.set_room_queue(state.queue, index);
            }
            return;
        }
        let same_track = self.current().is_some_and(|track| track.id == id);
        if same_track && self.player.loading {
            return;
        }
        if same_track && self.player.sink.is_some() {
            if let Some(index) = index.filter(|_| state.queue.len() > 1) {
                self.set_room_queue(state.queue, index);
            }
            self.align_room_playback(position, state.paused);
        } else if self
            .together
            .lookup_failed
            .as_ref()
            .is_some_and(|(failed, at)| failed == &id && at.elapsed() < Duration::from_secs(5))
        {
            return;
        } else if let Some(index) = index {
            self.set_room_queue(state.queue, index);
            self.play_at(index, position, state.paused);
            self.together.lookup_failed = Some((id, Instant::now()));
        } else if self.together.lookup.as_ref() != Some(&id) {
            self.together.lookup = Some(id.clone());
            let api = self.api.clone();
            let epoch = self.together.epoch;
            let auth = self.auth_rev;
            let requested = id.clone();
            self.task(
                async move { api.track(&requested).await },
                move |app, result| {
                    if app.together.epoch != epoch
                        || app.auth_rev != auth
                        || app.together.lookup.as_ref() != Some(&id)
                    {
                        return;
                    }
                    app.together.lookup = None;
                    match result {
                        Ok(mut track) => {
                            track.id = id.clone();
                            app.set_room_queue(vec![track], 0);
                            app.play_at(0, state.position(), state.paused);
                            app.together.lookup_failed = Some((id, Instant::now()));
                        }
                        Err(error) => {
                            app.together.lookup_failed = Some((id.clone(), Instant::now()));
                            if app
                                .together
                                .room()
                                .is_some_and(|room| room.lan_port.is_none())
                            {
                                app.player.sink = None;
                                app.set_room_queue(
                                    vec![TrackDto {
                                        id: id.clone(),
                                        ..Default::default()
                                    }],
                                    0,
                                );
                                if app.request_room_fallback(&id) {
                                    return;
                                }
                            }
                            app.together.error = Some(error);
                        }
                    }
                },
            );
        }
    }

    pub(super) fn align_room_playback(&mut self, position: i64, paused: bool) {
        if let Some(sink) = &self.player.sink {
            if paused {
                sink.pause();
            } else {
                sink.play();
            }
        }
        if self.pos().abs_diff(position) > DRIFT_MS as u64 {
            self.seek_to(position);
        }
    }

    pub(super) fn set_room_queue(&mut self, queue: Vec<TrackDto>, index: usize) {
        self.view.playlist_play_rev += 1;
        self.player.wave = None;
        self.player.fetching = false;
        self.player.shuffle = false;
        self.player.queue = queue;
        self.player.index = index;
        if self.page == Page::Queue {
            self.content.tracks = self.player.queue.clone();
            self.content.session = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_duplicate_catalog_track_without_accepting_paths() {
        let mut state: Playback = serde_json::from_value(json!({
            "kind":"state", "trackId":"5", "paused":false, "positionMs":1000,
            "updatedAt":clock_ms(), "index":3,
            "queue":[{"id":"5"},{"id":"local:secret.mp3"},{"id":"6"},{"id":"5"}]
        }))
        .unwrap();
        assert_eq!(state.select("5"), Some(2));
        assert_eq!(state.queue.len(), 3);
        assert!(!catalog_id("5:https://example.invalid"));
    }

    #[test]
    fn guest_applies_host_pause_and_queue_without_fetching_audio() {
        let ctx = eframe::egui::Context::default();
        let logo = ctx.load_texture(
            "fixture",
            eframe::egui::ColorImage::default(),
            Default::default(),
        );
        let (tx, rx) = std::sync::mpsc::channel();
        let mut app = App::from_prefs(ctx, Default::default(), logo, tx, rx);
        app.uid = 1;
        app.login = false;
        app.player.queue = vec![TrackDto {
            id: "5".into(),
            ..Default::default()
        }];
        let (sink, _output) = rodio::Sink::new_idle();
        app.player.sink = Some(sink);
        let state: Playback = serde_json::from_value(json!({
            "kind":"state", "trackId":"5", "paused":true, "positionMs":0,
            "updatedAt":clock_ms(), "index":1,
            "queue":[{"id":"4"},{"id":"5"},{"id":"6"}]
        }))
        .unwrap();
        app.apply_playback(state);
        assert_eq!(app.player.index, 1);
        assert_eq!(app.player.queue.len(), 3);
        assert!(app.player.sink.as_ref().unwrap().is_paused());
        let state: Playback = serde_json::from_value(json!({
            "kind":"state", "trackId":"5", "paused":false, "positionMs":0,
            "updatedAt":clock_ms()
        }))
        .unwrap();
        app.apply_playback(state);
        assert!(!app.player.sink.as_ref().unwrap().is_paused());
        assert_eq!(app.player.queue.len(), 3);
    }
}

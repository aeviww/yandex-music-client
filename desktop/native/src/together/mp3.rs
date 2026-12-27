use super::{relay::media, Transport};
use crate::{App, TrackDto};
use futures_util::future::{AbortHandle, Abortable};
use serde::{Deserialize, Serialize};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

const PREFIX: &str = "local:room-mp3:";

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct SharedMp3 {
    pub id: String,
    pub title: String,
}

impl SharedMp3 {
    fn track_id(&self) -> String {
        format!("{PREFIX}{}", self.id)
    }

    fn track(&self) -> TrackDto {
        TrackDto {
            id: self.track_id(),
            title: self.title.chars().take(128).collect(),
            available: true,
            ..Default::default()
        }
    }
}

struct Audio {
    shared: SharedMp3,
    bytes: Arc<[u8]>,
}

struct Target {
    id: String,
    position: i64,
    paused: bool,
    received: Instant,
}

impl Target {
    fn position(&self) -> i64 {
        if self.paused {
            self.position
        } else {
            self.position
                .saturating_add(self.received.elapsed().as_millis() as i64)
        }
    }
}

#[derive(Default)]
pub(crate) struct Mp3Sync {
    audio: Option<Audio>,
    download: Option<AbortHandle>,
    target: Option<Target>,
    generation: u64,
    retry_after: Option<Instant>,
    pub error: Option<String>,
}

impl Mp3Sync {
    pub fn downloading(&self) -> bool {
        self.download.is_some()
    }

    pub fn audio(&self, id: &str) -> Option<Arc<[u8]>> {
        let id = id.strip_prefix(PREFIX)?;
        let audio = self.audio.as_ref().filter(|audio| audio.shared.id == id)?;
        Some(audio.bytes.clone())
    }

    pub(super) fn shared(&self, id: &str) -> Option<SharedMp3> {
        let id = id.strip_prefix(PREFIX)?;
        self.audio
            .as_ref()
            .filter(|audio| audio.shared.id == id)
            .map(|audio| audio.shared.clone())
    }

    pub(super) fn cancel_download(&mut self) {
        self.generation += 1;
        if let Some(download) = self.download.take() {
            download.abort();
        }
        self.target = None;
        self.retry_after = None;
    }

    pub(super) fn expects(&self, id: &str) -> bool {
        self.target
            .as_ref()
            .is_none_or(|target| id.strip_prefix(PREFIX) == Some(&target.id))
    }
}

impl Drop for Mp3Sync {
    fn drop(&mut self) {
        self.cancel_download();
    }
}

pub(crate) fn is_room_mp3(id: &str) -> bool {
    id.starts_with(PREFIX)
}

impl App {
    pub(super) fn apply_shared_mp3(&mut self, shared: SharedMp3, position: i64, paused: bool) {
        let Some(Transport::Relay(relay)) = self.together.transport.as_ref() else {
            return;
        };
        let relay = relay.clone();
        let status = relay.status();
        if !status.connected || status.is_host() || !media::valid_id(&shared.id) {
            return;
        }

        let track_id = shared.track_id();
        if self
            .together
            .mp3
            .target
            .as_ref()
            .is_some_and(|target| target.id != shared.id)
        {
            self.together.mp3.cancel_download();
            self.together.mp3.error = None;
        }
        self.together.mp3.target = Some(Target {
            id: shared.id.clone(),
            position,
            paused,
            received: Instant::now(),
        });

        if self.current().is_some_and(|track| track.id == track_id)
            && (self.player.loading || self.player.sink.is_some())
        {
            if !self.player.loading {
                self.align_room_playback(position, paused);
            }
            return;
        }
        if let Some(sink) = &self.player.sink {
            sink.pause();
        }
        if self.together.mp3.downloading()
            || self
                .together
                .mp3
                .retry_after
                .is_some_and(|at| at > Instant::now())
        {
            return;
        }
        if let Some(bytes) = self.together.mp3.audio(&track_id) {
            self.together.mp3.retry_after = Some(Instant::now() + Duration::from_secs(8));
            self.install_room_mp3(shared, bytes, position, paused);
            return;
        }

        if self.player.loading {
            self.player.serial += 1;
            self.player.loading = false;
        }
        self.together.ready = None;
        let _ = self
            .together
            .send(serde_json::json!({"kind":"ready","ready":false}));
        let epoch = self.together.epoch;
        let host = status.host;
        let id = shared.id.clone();
        let (abort, registration) = AbortHandle::new_pair();
        self.together.mp3.download = Some(abort);
        self.together.mp3.generation += 1;
        let generation = self.together.mp3.generation;
        self.task(
            async move {
                Abortable::new(media::download(&relay, &id), registration)
                    .await
                    .map_err(|_| "Загрузка MP3 отменена".to_owned())?
            },
            move |app, result| {
                let mp3 = &mut app.together.mp3;
                let room = app
                    .together
                    .transport
                    .as_ref()
                    .and_then(|transport| match transport {
                        Transport::Relay(relay) => Some(relay.status()),
                        _ => None,
                    });
                if app.together.epoch != epoch || mp3.generation != generation {
                    return;
                }
                mp3.download = None;
                if !room.is_some_and(|room| room.connected && room.host == host) {
                    return;
                }
                mp3.retry_after = Some(Instant::now() + Duration::from_secs(8));
                match result {
                    Ok(bytes) => {
                        let target = mp3.target.as_ref().expect("active MP3 download");
                        let (position, paused) = (target.position(), target.paused);
                        app.install_room_mp3(shared, bytes, position, paused);
                    }
                    Err(error) => mp3.error = Some(error),
                }
            },
        );
    }

    fn install_room_mp3(
        &mut self,
        shared: SharedMp3,
        bytes: Arc<[u8]>,
        position: i64,
        paused: bool,
    ) {
        let track = shared.track();
        self.together.mp3.error = None;
        self.together.mp3.audio = Some(Audio { shared, bytes });
        self.set_room_queue(vec![track], 0);
        self.play_at(0, position, paused);
    }
}

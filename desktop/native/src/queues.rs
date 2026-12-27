use crate::yandex::{DeviceQueue, QueueTrack, RestoredQueue};
use crate::{App, Page, TrackDto};
use std::time::{Duration, Instant};

#[derive(Default)]
pub(crate) struct Queues {
    pub list: Option<Vec<DeviceQueue>>,
    pub selected: Option<RestoredQueue>,
    pub loading: bool,
    pub error: Option<String>,
    pub sync_error: Option<String>,
    in_flight: bool,
    check_at: Option<Instant>,
    published: Option<Published>,
}

struct Published {
    id: String,
    tracks: Vec<QueueTrack>,
    index: usize,
}

fn snapshot(queue: &[TrackDto], current: usize) -> Option<(Vec<QueueTrack>, usize)> {
    let remote = |track: &TrackDto| !track.id.is_empty() && !track.id.starts_with("local:");
    if !queue.get(current).is_some_and(remote) {
        return None;
    }

    let index = queue[..current]
        .iter()
        .filter(|track| remote(track))
        .count();
    let tracks = queue
        .iter()
        .filter(|track| remote(track))
        .map(|track| QueueTrack {
            id: track.id.clone(),
            album_id: track.album_id.clone(),
        })
        .collect();
    Some((tracks, index))
}

impl App {
    fn queue_device(&mut self) -> String {
        if self.prefs.queue_device.is_empty() {
            let mut bytes = rand::random::<[u8; 16]>();
            bytes[6] = (bytes[6] & 0x0f) | 0x40;
            bytes[8] = (bytes[8] & 0x3f) | 0x80;
            let value = u128::from_be_bytes(bytes);
            self.prefs.queue_device = format!(
                "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
                value >> 96,
                (value >> 80) as u16,
                (value >> 64) as u16,
                (value >> 48) as u16,
                value & 0xffff_ffff_ffff,
            );
            self.save_prefs();
        }
        self.prefs.queue_device.clone()
    }

    pub(crate) fn load_device_queues(&mut self) {
        if self.uid == 0 || self.view.queues.loading {
            return;
        }
        let device = self.queue_device();
        let api = self.api.clone();
        let auth = self.auth_rev;
        self.view.queues.loading = true;
        self.view.queues.error = None;
        self.view.queues.selected = None;
        self.task(
            async move { api.device_queues(&device).await },
            move |app, result| {
                if app.auth_rev == auth {
                    let state = &mut app.view.queues;
                    state.loading = false;
                    match result {
                        Ok(queues) => state.list = Some(queues),
                        Err(error) => state.error = Some(error),
                    }
                }
            },
        );
    }

    pub(crate) fn select_device_queue(&mut self, id: String) {
        if self.uid == 0 || self.view.queues.loading {
            return;
        }
        let device = self.queue_device();
        let api = self.api.clone();
        let auth = self.auth_rev;
        self.view.queues.loading = true;
        self.view.queues.error = None;
        self.view.queues.selected = None;
        self.task(
            async move { api.read_device_queue(&device, &id).await },
            move |app, result| {
                if app.auth_rev == auth {
                    let state = &mut app.view.queues;
                    state.loading = false;
                    match result {
                        Ok(queue) => state.selected = Some(queue),
                        Err(error) => state.error = Some(error),
                    }
                }
            },
        );
    }

    pub(crate) fn play_device_queue(&mut self) {
        if let Some(queue) = self.view.queues.selected.take() {
            self.view.playlist_play_rev += 1;
            self.player.wave = None;
            self.player.fetching = false;
            self.player.shuffle = false;
            self.player.queue = queue.tracks;
            self.play(queue.index);
            if self.page == Page::Queue {
                self.load(Page::Queue, "Очередь");
            }
        }
    }

    pub(crate) fn sync_device_queue(&mut self) {
        if !self.prefs.sync_queue || self.uid == 0 || !self.playing() || self.view.queues.in_flight
        {
            return;
        }
        let now = Instant::now();
        if self.view.queues.check_at.is_some_and(|time| time > now) {
            return;
        }
        self.view.queues.check_at = Some(now + Duration::from_secs(1));
        let Some((tracks, index)) = snapshot(&self.player.queue, self.player.index) else {
            return;
        };
        let previous = self
            .view
            .queues
            .published
            .as_ref()
            .filter(|queue| queue.tracks == tracks);
        if previous.is_some_and(|queue| queue.index == index) {
            return;
        }
        let previous_id = previous.map(|queue| queue.id.clone());
        let api = self.api.clone();
        let device = self.queue_device();
        let auth = self.auth_rev;
        self.view.queues.in_flight = true;
        self.task(
            async move {
                if let Some(id) = previous_id {
                    if api.update_device_queue(&device, &id, index).await? {
                        return Ok(Published { id, tracks, index });
                    }
                }
                let id = api.publish_device_queue(&device, &tracks, index).await?;
                Ok(Published { id, tracks, index })
            },
            move |app, result| {
                if app.auth_rev != auth {
                    return;
                }
                let state = &mut app.view.queues;
                state.in_flight = false;
                match result {
                    Ok(queue) => {
                        state.published = Some(queue);
                        state.sync_error = None;
                    }
                    Err(error) => {
                        state.check_at = Some(Instant::now() + Duration::from_secs(10));
                        state.sync_error = Some(error);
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
    fn snapshot_excludes_local_tracks_and_preserves_remote_positions() {
        let tracks = ["local:a", "1", "local:b", "2", "1"].map(|id| TrackDto {
            id: id.into(),
            ..TrackDto::default()
        });
        assert!(snapshot(&tracks, 2).is_none());
        let (snapshot, index) = snapshot(&tracks, 3).unwrap();
        assert_eq!(index, 1);
        assert_eq!(
            snapshot.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(),
            ["1", "2", "1"]
        );
    }
}

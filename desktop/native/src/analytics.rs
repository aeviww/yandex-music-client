//! Opt-in anonymous native usage statistics, matching Tauri's public event contract.
use crate::network::CheckedRequest;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::{sync::mpsc, task::JoinHandle};

const ENDPOINT: &str = "https://analytics.aevi.lol/events";
const REASON: &str = "статистика запусков";
const VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "-native");

pub(crate) fn available() -> bool {
    option_env!("MASHIRO_ANALYTICS_DISABLED") != Some("true")
        && option_env!("VITE_ANALYTICS_DISABLED") != Some("true")
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct AnalyticsPrefs {
    pub(crate) consent: Option<bool>,
    pub(crate) installation: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Event {
    Opened = 1,
    Playback = 2,
    Wave = 4,
    Lyrics = 8,
}
impl Event {
    fn name(self) -> &'static str {
        match self {
            Self::Opened => "app_opened",
            Self::Playback => "playback_started",
            Self::Wave => "wave_started",
            Self::Lyrics => "lyrics_opened",
        }
    }
}

#[derive(Serialize)]
struct Payload<'a> {
    event: &'static str,
    session: &'a str,
    version: &'static str,
}

fn payload(event: Event, installation: &str) -> Payload<'_> {
    Payload {
        event: event.name(),
        session: installation,
        version: VERSION,
    }
}

fn new_id() -> String {
    let mut bytes = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    bytes[6] = (bytes[6] & 15) | 64;
    bytes[8] = (bytes[8] & 63) | 128;
    let h = hex::encode(bytes);
    format!(
        "{}-{}-{}-{}-{}",
        &h[..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..]
    )
}

fn valid_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    if bytes.len() != 36
        || bytes[14] != b'4'
        || !matches!(bytes[19], b'8' | b'9' | b'a' | b'b' | b'A' | b'B')
    {
        return false;
    }
    bytes.iter().enumerate().all(|(index, b)| {
        if matches!(index, 8 | 13 | 18 | 23) {
            *b == b'-'
        } else {
            b.is_ascii_hexdigit()
        }
    })
}

#[derive(Default)]
pub(crate) struct Analytics {
    seen: u8,
    worker: Option<(mpsc::UnboundedSender<Event>, JoinHandle<()>)>,
}

impl Analytics {
    fn stop(&mut self, prefs: &mut AnalyticsPrefs) -> bool {
        if let Some((_, worker)) = self.worker.take() {
            worker.abort();
        }
        self.seen = 0;
        let changed = !prefs.installation.is_empty();
        prefs.installation.clear();
        changed
    }

    pub(crate) fn set_consent(&mut self, prefs: &mut AnalyticsPrefs, enabled: bool) -> bool {
        let enabled = enabled && available();
        let mut changed = prefs.consent != Some(enabled);
        prefs.consent = Some(enabled);
        if !enabled {
            changed |= self.stop(prefs);
        }
        changed
    }

    /// Call continuously with the current playback/lyrics state. Persist settings when true.
    pub(crate) fn tick(
        &mut self,
        prefs: &mut AnalyticsPrefs,
        playing: bool,
        wave: bool,
        lyrics: bool,
    ) -> bool {
        if !available() || prefs.consent != Some(true) {
            return self.stop(prefs);
        }

        let mut changed = false;
        if !valid_id(&prefs.installation) {
            prefs.installation = new_id();
            changed = true;
        }

        // Worker is spawned only once per opt-in period. A network failure ends the worker
        // rather than repeatedly retrying. No token, credentials, account or track IDs.
        if self.worker.is_none() {
            let installation = prefs.installation.clone();
            let (send, receive) = mpsc::unbounded_channel();
            self.worker = Some((send, tokio::spawn(publish(installation, receive))));
        }

        for (event, active) in [
            (Event::Opened, true),
            (Event::Playback, playing),
            (Event::Wave, playing && wave),
            (Event::Lyrics, lyrics),
        ] {
            let bit = event as u8;
            if active && self.seen & bit == 0 {
                self.seen |= bit;
                if let Some((sender, _)) = &self.worker {
                    let _ = sender.send(event);
                }
            }
        }
        changed
    }
}

impl Drop for Analytics {
    fn drop(&mut self) {
        if let Some((_, worker)) = self.worker.take() {
            worker.abort();
        }
    }
}

async fn publish(installation: String, mut receive: mpsc::UnboundedReceiver<Event>) {
    let Ok(client) = crate::network::builder()
        .timeout(Duration::from_secs(8))
        .build()
    else {
        return;
    };
    while let Some(event) = receive.recv().await {
        let result = client
            .post(ENDPOINT)
            .json(&payload(event, &installation))
            .send_checked(REASON)
            .await
            .and_then(|response| {
                response
                    .error_for_status()
                    .map_err(|error| error.to_string())
            });
        if !matches!(result, Ok(response) if response.status().is_success()) {
            return;
        }
    }
}

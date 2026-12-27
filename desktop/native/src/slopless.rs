//! AI suspicion markers using Slopless artist statistics, matching Mashiro Tauri.
//! Data source: https://github.com/alexeyfv/slopless (GPL-3.0).
//! Only the public primary artist ID is sent; no Yandex credentials are shared.
use crate::network::CheckedRequest;
use crate::yandex::{TrackDto, Yandex};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;

const API: &str = "https://slopless.art/api/artist";
const REASON: &str = "Проверка AI-треков";
const MAX_CACHE: usize = 4096;
const RESULT_TTL: Duration = Duration::from_secs(60 * 60);
const FAILURE_TTL: Duration = Duration::from_secs(60);
static CONCURRENCY: Semaphore = Semaphore::const_new(4);

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct ArtistStats {
    pub(crate) ai_tracks: u64,
    pub(crate) total_tracks: u64,
}

impl ArtistStats {
    fn is_ai(self) -> bool {
        // Tauri identifies suspected AI artists at >= 5% of classified tracks.
        self.total_tracks > 0 && u128::from(self.ai_tracks) * 20 >= u128::from(self.total_tracks)
    }
}

type Entry = (Instant, Result<ArtistStats, String>);

fn cache() -> &'static Mutex<HashMap<String, Entry>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Entry>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn get(id: &str) -> Option<Result<ArtistStats, String>> {
    let c = cache().lock().ok()?;
    let (until, value) = c.get(id)?;
    (*until > Instant::now()).then(|| value.clone())
}

fn put(id: &str, value: Result<ArtistStats, String>) {
    if let Ok(mut c) = cache().lock() {
        let now = Instant::now();
        if c.len() >= MAX_CACHE {
            c.retain(|_, (until, _)| *until > now);
            if c.len() >= MAX_CACHE {
                if let Some(key) = c
                    .iter()
                    .min_by_key(|(_, (until, _))| *until)
                    .map(|(key, _)| key.clone())
                {
                    c.remove(&key);
                }
            }
        }
        let ttl = if value.is_ok() {
            RESULT_TTL
        } else {
            FAILURE_TTL
        };
        c.insert(id.to_owned(), (now + ttl, value));
    }
}

fn primary_artist_id(track: &TrackDto) -> Option<&str> {
    let id = track.artists.first()?.id.as_str();
    (!id.is_empty() && id.len() <= 20 && id.bytes().all(|b| b.is_ascii_digit())).then_some(id)
}

fn client() -> Result<&'static reqwest::Client, String> {
    static CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            crate::network::builder()
                .timeout(Duration::from_secs(8))
                .build()
                .map_err(|error| error.to_string())
        })
        .as_ref()
        .map_err(Clone::clone)
}

async fn fetch(id: &str) -> Result<ArtistStats, String> {
    let response = client()?
        .get(format!("{API}/{id}"))
        .send_checked(REASON)
        .await?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(ArtistStats::default());
    }
    response
        .error_for_status()
        .map_err(|error| error.to_string())?
        .json()
        .await
        .map_err(|error| error.to_string())
}

pub(crate) fn cached(track: &TrackDto) -> Option<bool> {
    match primary_artist_id(track) {
        Some(id) => get(id).map(|result| result.is_ok_and(ArtistStats::is_ai)),
        None => Some(false),
    }
}

pub(crate) fn is_ai(track: &TrackDto) -> bool {
    cached(track).unwrap_or(false)
}

pub(crate) async fn check(_api: &Yandex, track: &TrackDto) -> Result<bool, String> {
    let Some(id) = primary_artist_id(track) else {
        return Ok(false);
    };
    if let Some(result) = get(id) {
        return result.map(ArtistStats::is_ai);
    }
    let _permit = CONCURRENCY
        .acquire()
        .await
        .map_err(|error| error.to_string())?;
    if let Some(result) = get(id) {
        return result.map(ArtistStats::is_ai);
    }
    let result = fetch(id).await;
    put(id, result.clone());
    result.map(ArtistStats::is_ai)
}

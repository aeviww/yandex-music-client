//! Playback, queue, library, rating and session services.
use super::*;

mod local_media;
mod playback;
mod queue;
mod ratings;
mod session;
mod wave_session;
pub(crate) use wave_session::{fetch_wave, wave_seed_plan, WaveFeedbackJob, WaveRequest};

pub(crate) use local_media::embedded_cover;
pub(crate) use ratings::{rating_key, RatingIntent, RatingRow};

pub fn artist(t: &TrackDto) -> String {
    t.artists
        .iter()
        .map(|v| v.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}
pub fn clock(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    format!("{}:{:02}", s / 60, s % 60)
}

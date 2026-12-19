mod http;
mod lrc;
mod model;
mod providers;

pub(crate) use model::LrcLyrics;
pub(crate) use providers::lrclib;
use providers::{netease, ovh};
use std::time::Duration;

pub(crate) async fn lookup_extra(
    source: &str,
    title: &str,
    artist: &str,
    duration: Option<f64>,
) -> Result<Option<LrcLyrics>, String> {
    if artist.trim().is_empty() || title.trim().is_empty() {
        return Ok(None);
    }
    let lookup = async {
        match source {
            "netease" => netease::lookup(title, artist, duration).await,
            "ovh" => ovh::lookup(title, artist, duration).await,
            _ => Err("Неизвестный источник".to_string()),
        }
    };
    tokio::time::timeout(Duration::from_secs(5), lookup)
        .await
        .map_err(|_| "Источник не ответил".to_string())?
}

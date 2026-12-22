mod http;
mod lrc;
mod model;
mod providers;
pub mod translate;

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

use crate::{Content, LyricsLineDto, TrackDto, Yandex};
pub async fn load(
    api: &Yandex,
    t: &TrackDto,
    provider: usize,
    c: &mut Content,
) -> Result<(), String> {
    let by = crate::music::artist(t);
    let duration = t.duration_ms.map(|v| v as f64 / 1000.);
    let order: &[usize] = if provider == 0 {
        &[1, 2, 3, 4]
    } else {
        std::slice::from_ref(&provider)
    };
    for &source in order {
        if source == 1 {
            if !t.id.starts_with("local:") {
                match api.lyrics(&t.id).await {
                    Ok(l) if !l.lines.is_empty() => {
                        c.writers = l.writers;
                        c.lyrics = l.lines;
                        c.origin = "Яндекс Музыка".into();
                        return Ok(());
                    }
                    Err(e) if provider != 0 => return Err(e),
                    _ => {}
                }
            }
            continue;
        }
        let result = if source == 2 {
            lrclib::lookup(
                t.title.clone(),
                by.clone(),
                t.album_title.clone(),
                duration,
                None,
            )
            .await
        } else {
            lookup_extra(
                if source == 3 { "netease" } else { "ovh" },
                &t.title,
                &by,
                duration,
            )
            .await
        };
        match result {
            Ok(Some(l)) if !l.lines.is_empty() => {
                c.origin = l.source;
                c.lyrics = l
                    .lines
                    .into_iter()
                    .map(|line| LyricsLineDto {
                        time_ms: line.time_ms,
                        text: line.text,
                    })
                    .collect();
                return Ok(());
            }
            Err(e) if provider != 0 => return Err(e),
            _ => {}
        }
    }
    Err("Текст песни не найден".into())
}

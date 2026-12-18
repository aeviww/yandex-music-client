use crate::lyrics::{self, LrcLyrics};
use crate::state::AppState;
use crate::yandex::{LyricsDto, Yandex};
use tauri::State;

#[tauri::command]
pub async fn get_lyrics(id: String, state: State<'_, AppState>) -> Result<LyricsDto, String> {
    let session = state.session()?;
    Yandex::new(&session.token).lyrics(&id).await
}

#[tauri::command]
pub async fn lrclib_lookup(
    title: String,
    artist: String,
    album: Option<String>,
    duration: Option<f64>,
    force: Option<bool>,
) -> Result<Option<LrcLyrics>, String> {
    lyrics::lrclib::lookup(title, artist, album, duration, force).await
}

#[tauri::command]
pub fn lrclib_clear_cache() {
    lyrics::lrclib::clear_cache();
}

#[tauri::command]
pub async fn extra_lyrics(
    source: String,
    title: String,
    artist: String,
    duration: Option<f64>,
) -> Result<Option<LrcLyrics>, String> {
    lyrics::lookup_extra(&source, &title, &artist, duration).await
}

use tauri::State;

use crate::state::AppState;
use crate::yandex::{StreamDto, Yandex};

#[tauri::command]
pub async fn get_stream(
    id: String,
    quality: Option<String>,
    state: State<'_, AppState>,
) -> Result<StreamDto, String> {
    let session = state.session()?;
    let quality = quality.unwrap_or_else(|| "lossless".to_string());
    Yandex::new(&session.token).stream(&id, &quality).await
}

#[tauri::command]
pub fn clear_stream_cache() {
    crate::proxy::clear();
}

#[tauri::command]
pub async fn prefetch_stream(url: String) -> Result<(), String> {
    crate::proxy::warm(url).await;
    Ok(())
}

use crate::state::AppState;
use crate::yandex::{urlencode, Yandex};
use serde_json::Value;
use tauri::State;

#[tauri::command]
pub async fn music_section(
    section: String,
    id: String,
    state: State<'_, AppState>,
) -> Result<Value, String> {
    let session = state.session()?;
    let client = Yandex::new(&session.token);
    let id = urlencode(&id);
    let path = match section.as_str() {
        "clips" => format!("/artists/{id}/blocks/artist-clips"),
        "donations" => format!("/artists/{id}/blocks/artist-donation"),
        "similarArtists" => format!("/artists/{id}/similar"),
        _ => return Err("Неизвестный раздел".into()),
    };
    client.get_result(&path).await
}

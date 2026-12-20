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
        "likedArtists" => format!("/users/{}/likes/artists", session.uid),
        "likedAlbums" => format!("/users/{}/likes/albums", session.uid),
        "dislikedArtists" => format!("/users/{}/dislikes/artists", session.uid),
        "dislikedTracks" => {
            let ids = client.disliked_ids(session.uid).await?;
            let tracks = client.tracks_by_ids(&ids).await?;
            return serde_json::to_value(tracks).map_err(|e| e.to_string());
        }
        "pins" => "/pins".into(),
        _ => return Err("Неизвестный раздел".into()),
    };
    client.get_result(&path).await
}

#[tauri::command]
pub async fn set_music_pin(
    kind: String,
    id: String,
    pinned: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    Yandex::new(&state.session()?.token)
        .set_pin(&kind, &id, pinned)
        .await
}

#[tauri::command]
pub async fn pinned_tracks(
    uid: i64,
    change: Option<(String, String, bool)>,
    state: State<'_, AppState>,
) -> Result<Vec<crate::yandex::TrackDto>, String> {
    let session = state.session()?;
    if session.uid != uid {
        return Err("Аккаунт изменился".into());
    }
    Yandex::new(&session.token).pinned_tracks(uid, change).await
}

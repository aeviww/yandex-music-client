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
        "clipStream" => return super::clips::stream(&id).await,
        "trackClips" | "trackBackground" => {
            let tracks = client
                .get_result(&format!("/tracks?track-ids={id}"))
                .await?;
            if section == "trackBackground" {
                let track = &tracks[0];
                if let Some(url) = track["backgroundVideoUri"].as_str()
                    .or_else(|| track["albums"][0]["backgroundVideoUrl"].as_str())
                    .filter(|url| !url.is_empty())
                {
                    return Ok(serde_json::json!({ "video": url }));
                }
            }
            let ids = tracks[0]["clipIds"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|value| crate::yandex::val_to_id(value).parse::<u64>().ok())
                .take(12)
                .map(|n| n.to_string())
                .collect::<Vec<_>>();
            if ids.is_empty() {
                return Ok(serde_json::json!([]));
            }
            format!("/clips?clipIds={}", ids.join(","))
        }
        "clips" => return super::clips::artist_clips(&client, &id).await,
        "clipDetails" => {
            let clip = id.parse::<u64>().map_err(|_| "Неверный номер клипа")?;
            format!("/clips?clipIds={clip}")
        }
        "donations" => format!("/artists/{id}/blocks/artist-donation"),
        "similarArtists" => format!("/artists/{id}/similar"),
        "likedArtists" => {
            let artists = client.liked_artists(session.uid).await?;
            return serde_json::to_value(artists).map_err(|e| e.to_string());
        }
        "likedAlbums" => {
            let albums = client.liked_albums(session.uid).await?;
            return serde_json::to_value(albums).map_err(|e| e.to_string());
        }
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

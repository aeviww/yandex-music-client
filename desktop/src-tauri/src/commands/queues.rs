use crate::network::CheckedRequest;
use crate::state::AppState;
use crate::yandex::{Yandex, BASE, MUSIC_CLIENT};
use serde_json::{json, Value};
use tauri::State;

#[derive(serde::Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum QueueAction {
    Position { id: String, index: usize },
    Publish { tracks: Vec<Value>, index: usize, modified: String },
}

#[tauri::command]
pub async fn device_queue(
    uid: i64,
    device: String,
    request: QueueAction,
    state: State<'_, AppState>,
) -> Result<Value, String> {
    let session = state.session()?;
    if session.uid != uid {
        return Err("Аккаунт изменился".into());
    }
    let client = Yandex::new(&session.token);
    let url = format!("{BASE}/queues");
    let builder = match request {
        QueueAction::Position { id, index } => client.http
            .post(format!("{url}/{}/update-position", crate::yandex::urlencode(&id)))
            .query(&[("currentIndex", index)])
            .form(&[("isInteractive", "false")]),
        QueueAction::Publish { tracks, index, modified } => client.http.post(url).json(&json!({
            "context": { "type": "various", "description": "Mashiro" },
            "tracks": tracks,
            "currentIndex": index,
            "modified": modified,
            "from": "mashiro"
        })),
    };
    let header = format!("os={}; os_version=1; device_id={device}; model=Mashiro; manufacturer=Mashiro", std::env::consts::OS);
    let response = builder
        .header("Authorization", client.auth())
        .header("X-Yandex-Music-Client", MUSIC_CLIENT)
        .header("X-Yandex-Music-Device", header)
        .send_checked("Очередь воспроизведения")
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;
    let body: Value = response.json().await.map_err(|e| e.to_string())?;
    body.get("result").cloned().ok_or_else(|| "Не удалось обновить очередь".into())
}

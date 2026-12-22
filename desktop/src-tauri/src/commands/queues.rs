use crate::network::CheckedRequest;
use crate::state::AppState;
use crate::yandex::{Yandex, BASE, MUSIC_CLIENT};
use serde_json::{json, Value};
use tauri::State;

#[derive(serde::Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum QueueAction {
    List,
    Read {
        id: String,
    },
    Position {
        id: String,
        index: usize,
    },
    Publish {
        tracks: Vec<Value>,
        index: usize,
        modified: String,
    },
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
    let read = matches!(request, QueueAction::Read { .. });
    let builder = match request {
        QueueAction::List => client.http.get(url),
        QueueAction::Read { id } => client
            .http
            .get(format!("{url}/{}", crate::yandex::urlencode(&id))),
        QueueAction::Position { id, index } => client
            .http
            .post(format!(
                "{url}/{}/update-position",
                crate::yandex::urlencode(&id)
            ))
            .query(&[("currentIndex", index)])
            .form(&[("isInteractive", "false")]),
        QueueAction::Publish {
            tracks,
            index,
            modified,
        } => client.http.post(url).json(&json!({
            "context": { "type": "various", "description": "Mashiro" },
            "tracks": tracks,
            "currentIndex": index,
            "modified": modified,
            "from": "mashiro"
        })),
    };
    let header = format!(
        "os={}; os_version=1; device_id={device}; model=Mashiro; manufacturer=Mashiro",
        std::env::consts::OS
    );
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
    if read {
        let queue = &body["result"];
        let tracks = queue["tracks"].as_array().ok_or("Очередь пуста")?;
        let ids: Vec<String> = tracks
            .iter()
            .map(|t| {
                let id = t.get("id").or_else(|| t.get("trackId")).unwrap_or(t);
                id.as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| id.to_string())
            })
            .collect();
        let details = client.tracks_by_ids(&ids).await?;
        return Ok(json!({ "ids": ids, "index": queue["currentIndex"], "tracks": details }));
    }
    body.get("result")
        .cloned()
        .ok_or_else(|| "Не удалось обновить очередь".into())
}

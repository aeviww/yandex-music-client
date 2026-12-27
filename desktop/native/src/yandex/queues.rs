use super::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

#[derive(Deserialize)]
pub(crate) struct DeviceQueue {
    pub id: String,
    #[serde(default)]
    pub modified: String,
    pub context: Option<QueueContext>,
}

#[derive(Deserialize)]
pub(crate) struct QueueContext {
    pub description: Option<String>,
}

#[derive(PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct QueueTrack {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub album_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum TrackId {
    Text(String),
    Number(u64),
}

impl TrackId {
    fn into_string(self) -> String {
        match self {
            Self::Text(id) => id,
            Self::Number(id) => id.to_string(),
        }
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum QueueEntry {
    Track {
        #[serde(alias = "trackId")]
        id: TrackId,
    },
    Id(TrackId),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RemoteQueue {
    tracks: Vec<QueueEntry>,
    #[serde(default)]
    current_index: Option<usize>,
}

pub(crate) struct RestoredQueue {
    pub tracks: Vec<TrackDto>,
    pub index: usize,
}

fn restore_queue(
    ids: &[String],
    current: usize,
    details: Vec<TrackDto>,
) -> Result<RestoredQueue, String> {
    let details: HashMap<_, _> = details.iter().map(|t| (t.id.as_str(), t)).collect();
    let mut tracks = Vec::new();
    let mut index = 0;
    for (position, id) in ids.iter().enumerate() {
        let track = details.get(id.as_str()).or_else(|| {
            let (id, _) = id.split_once(':')?;
            details.get(id)
        });
        if let Some(track) = track.filter(|track| track.available) {
            index += usize::from(position < current);
            tracks.push((*track).clone());
        }
    }
    if tracks.is_empty() {
        return Err("В очереди нет доступных треков".into());
    }
    Ok(RestoredQueue {
        index: index.min(tracks.len() - 1),
        tracks,
    })
}

impl Yandex {
    async fn queue_request(
        &self,
        request: reqwest::RequestBuilder,
        device: &str,
    ) -> Result<reqwest::Response, String> {
        let header = format!(
            "os={}; os_version=1; device_id={device}; model=Mashiro; manufacturer=Mashiro",
            std::env::consts::OS
        );
        request
            .header("Authorization", self.auth())
            .header("X-Yandex-Music-Client", MUSIC_CLIENT)
            .header("X-Yandex-Music-Device", header)
            .send_checked("Очередь воспроизведения")
            .await
    }

    pub(crate) async fn device_queues(&self, device: &str) -> Result<Vec<DeviceQueue>, String> {
        #[derive(Deserialize)]
        struct QueueList {
            queues: Vec<DeviceQueue>,
        }
        let mut queues = self
            .queue_request(self.http.get(format!("{BASE}/queues")), device)
            .await?
            .error_for_status()
            .map_err(|e| e.to_string())?
            .json::<QueueResponse<QueueList>>()
            .await
            .map_err(|e| e.to_string())?
            .result
            .queues;
        queues.sort_by_cached_key(|queue| {
            std::cmp::Reverse(chrono::DateTime::parse_from_rfc3339(&queue.modified).ok())
        });
        Ok(queues)
    }

    pub(crate) async fn read_device_queue(
        &self,
        device: &str,
        id: &str,
    ) -> Result<RestoredQueue, String> {
        let queue = self
            .queue_request(
                self.http.get(format!("{BASE}/queues/{}", urlencode(id))),
                device,
            )
            .await?
            .error_for_status()
            .map_err(|e| e.to_string())?
            .json::<QueueResponse<RemoteQueue>>()
            .await
            .map_err(|e| e.to_string())?
            .result;
        let ids: Vec<_> = queue
            .tracks
            .into_iter()
            .map(|entry| match entry {
                QueueEntry::Track { id } | QueueEntry::Id(id) => id.into_string(),
            })
            .collect();
        let mut seen = HashSet::new();
        let unique: Vec<_> = ids.iter().filter(|id| seen.insert(*id)).cloned().collect();
        let details = self.tracks_by_ids(&unique).await?;
        restore_queue(&ids, queue.current_index.unwrap_or_default(), details)
    }

    pub(crate) async fn publish_device_queue(
        &self,
        device: &str,
        tracks: &[QueueTrack],
        index: usize,
    ) -> Result<String, String> {
        let result = self
            .queue_request(
                self.http.post(format!("{BASE}/queues")).json(&json!({
                    "context": { "type": "various", "description": "Mashiro" },
                    "tracks": tracks,
                    "currentIndex": index,
                    "modified": chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                    "from": "mashiro",
                })),
                device,
            )
            .await?
            .error_for_status()
            .map_err(|e| e.to_string())?
            .json::<QueueResponse<Value>>()
            .await
            .map_err(|e| e.to_string())?
            .result;
        result
            .as_str()
            .or_else(|| result["id"].as_str())
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| "Сервер не вернул ID очереди".into())
    }

    pub(crate) async fn update_device_queue(
        &self,
        device: &str,
        id: &str,
        index: usize,
    ) -> Result<bool, String> {
        let request = self
            .http
            .post(format!("{BASE}/queues/{}/update-position", urlencode(id)))
            .query(&[("currentIndex", index)])
            .form(&[("isInteractive", "false")]);
        let response = self.queue_request(request, device).await?;
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(false);
        }
        response.error_for_status().map_err(|e| e.to_string())?;
        Ok(true)
    }
}

#[derive(Deserialize)]
struct QueueResponse<T> {
    result: T,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_remote_order_and_position_with_missing_and_repeated_tracks() {
        let ids = ["20", "missing", "20:100", "40", "30"].map(str::to_owned);
        let details = [("30", true), ("40", false), ("20", true)]
            .map(|(id, available)| TrackDto {
                id: id.into(),
                available,
                ..TrackDto::default()
            })
            .to_vec();
        let queue = restore_queue(&ids, 3, details).unwrap();
        assert_eq!(queue.index, 2);
        assert_eq!(
            queue
                .tracks
                .iter()
                .map(|t| t.id.as_str())
                .collect::<Vec<_>>(),
            ["20", "20", "30"]
        );
    }
}

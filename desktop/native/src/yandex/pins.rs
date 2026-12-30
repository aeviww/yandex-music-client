use super::*;

impl Yandex {
    pub async fn set_pin(&self, kind: &str, id: &str, pinned: bool) -> Result<(), String> {
        let body = match kind {
            "artist" => serde_json::json!({ "id": id }),
            "wave" => serde_json::json!({ "seeds": id }),
            _ => return Err("Неизвестный тип закрепления".into()),
        };
        let method = if pinned {
            reqwest::Method::PUT
        } else {
            reqwest::Method::DELETE
        };
        self.http
            .request(method, format!("{BASE}/pin/{kind}"))
            .header("Authorization", self.auth())
            .header("X-Yandex-Music-Client", MUSIC_CLIENT)
            .json(&body)
            .send_checked("Закрепления")
            .await
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

const PIN_TITLE: &str = "mashiro · Закреплённые треки";

impl Yandex {
    pub async fn pinned_tracks(
        &self,
        uid: i64,
        change: Option<(String, String, bool)>,
    ) -> Result<Vec<TrackDto>, String> {
        let playlists = self.playlists(uid).await?;
        let mut found = playlists.iter().filter(|p| p.title.eq_ignore_ascii_case(PIN_TITLE));
        let kind = match found.next() {
            Some(list) if found.next().is_none() => list.kind,
            Some(_) => return Err("Найдено несколько плейлистов закреплений".into()),
            None if matches!(change, Some((_, _, true))) => {
                self.playlist_create(uid, PIN_TITLE, false).await?.kind
            }
            None => return Ok(Vec::new()),
        };
        let snapshot = self
            .get_result(&format!("/users/{uid}/playlists/{kind}"))
            .await?;
        if snapshot["visibility"] != "private" || !snapshot["title"].as_str().is_some_and(|s| s.eq_ignore_ascii_case(PIN_TITLE)) {
            return Err("Проверьте приватность плейлиста закреплений".into());
        }
        let revision = snapshot["revision"]
            .as_i64()
            .ok_or("Нет версии плейлиста")?;
        let full: YPlaylistFull = serde_json::from_value(snapshot).map_err(|e| e.to_string())?;
        if let Some((id, album, pinned)) = change {
            let position = full.tracks.iter().position(|row| {
                row.track
                    .as_ref()
                    .is_some_and(|track| map_track(track).id == id)
            });
            let diff = match (position, pinned) {
                (None, true) => Some(serde_json::json!([{
                    "op": "insert", "at": 0, "tracks": [{ "id": id, "albumId": album }]
                }])),
                (Some(i), false) => Some(serde_json::json!([{
                    "op": "delete", "from": i, "to": i+1, "tracks": [{ "id": id, "albumId": album }]
                }])),
                _ => None,
            };
            if let Some(diff) = diff {
                self.commit_change(uid, kind, revision, &diff.to_string())
                    .await?;
                return self.playlist_tracks(uid, kind).await;
            }
        }
        Ok(full
            .tracks
            .iter()
            .filter_map(|row| row.track.as_ref())
            .map(map_track)
            .collect())
    }
}

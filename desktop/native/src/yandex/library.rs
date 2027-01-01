use super::*;
use crate::network::CheckedRequest;

impl Yandex {
    pub async fn like(&self, uid: i64, track_id: &str, dislike: bool) -> Result<bool, String> {
        self.set_like(uid, track_id, dislike, false).await
    }

    pub async fn set_like(
        &self,
        uid: i64,
        track_id: &str,
        dislike: bool,
        remove: bool,
    ) -> Result<bool, String> {
        if uid <= 0 {
            return Err("Нет данных аккаунта, войди заново".to_string());
        }
        let action = if remove { "remove" } else { "add-multiple" };
        let url = rating_url(uid, dislike, action);
        let status = self.post_track_ids(&url, track_id).await?;
        if status < 300 {
            return Ok(true);
        }
        if !remove {
            let legacy = rating_url(uid, dislike, "add");
            let retry = self.post_track_ids(&legacy, track_id).await?;
            if retry < 300 {
                return Ok(true);
            }
        }
        Err(format!("Не удалось обновить оценку: {status}"))
    }

    fn track_ids_request(&self, url: &str, track_id: &str) -> reqwest::RequestBuilder {
        self.http
            .post(url)
            .header("Authorization", self.auth())
            .header("X-Yandex-Music-Client", MUSIC_CLIENT)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(format!("track-ids={}", urlencode(track_id)))
    }

    async fn post_track_ids(&self, url: &str, track_id: &str) -> Result<u16, String> {
        let resp = self.track_ids_request(url, track_id)
            .send_checked("Данные Яндекс Музыки")
            .await
            .map_err(|e| e.to_string())?;
        Ok(resp.status().as_u16())
    }

    pub async fn disliked_ids(&self, uid: i64) -> Result<Vec<String>, String> {
        let result = self
            .get_result(&format!("/users/{uid}/dislikes/tracks"))
            .await?;
        Ok(result
            .get("library")
            .and_then(|l| l.get("tracks"))
            .and_then(|t| t.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.get("id").map(val_to_id))
                    .collect()
            })
            .unwrap_or_default())
    }

    pub async fn liked_ids(&self, uid: i64) -> Result<Vec<String>, String> {
        let result = self
            .get_result(&format!("/users/{uid}/likes/tracks"))
            .await?;
        Ok(result
            .get("library")
            .and_then(|l| l.get("tracks"))
            .and_then(|t| t.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.get("id").map(val_to_id))
                    .collect()
            })
            .unwrap_or_default())
    }

    pub async fn liked_tracks(&self, uid: i64) -> Result<Vec<TrackDto>, String> {
        let ids = self.liked_ids(uid).await?;
        self.tracks_by_ids(&ids).await
    }

    pub async fn liked_albums(&self, uid: i64) -> Result<Vec<AlbumBriefDto>, String> {
        let result = self
            .get_result(&format!("/users/{uid}/likes/albums?rich=true"))
            .await?;
        let mut albums = Vec::new();
        for entry in result.as_array().into_iter().flatten() {
            let raw = entry.get("album").unwrap_or(entry);
            let id = raw.get("id").map(val_to_id).unwrap_or_default();
            let title = raw
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if id.is_empty() || title.is_empty() {
                continue;
            }
            let uri = raw
                .get("coverUri")
                .and_then(|v| v.as_str())
                .or_else(|| raw.pointer("/cover/uri").and_then(|v| v.as_str()));
            let artist = raw
                .get("artists")
                .and_then(|v| v.as_array())
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|a| a.get("name").and_then(|n| n.as_str()))
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            albums.push(AlbumBriefDto {
                id,
                title: title.to_string(),
                artist,
                cover_url: img(uri, "400x400"),
                year: raw.get("year").and_then(|v| v.as_i64()),
            });
        }
        Ok(albums)
    }

    pub async fn liked_artists(&self, uid: i64) -> Result<Vec<ArtistDto>, String> {
        let result = self
            .get_result(&format!("/users/{uid}/likes/artists"))
            .await?;
        let mut artists = Vec::new();
        for entry in result.as_array().into_iter().flatten() {
            let raw = entry.get("artist").unwrap_or(entry);
            if let Ok(artist) = serde_json::from_value::<YArtist>(raw.clone()) {
                let mapped = map_artist(&artist);
                if !mapped.id.is_empty() && !mapped.name.is_empty() {
                    artists.push(mapped);
                }
            }
        }
        Ok(artists)
    }

    pub async fn tracks_by_ids(&self, ids: &[String]) -> Result<Vec<TrackDto>, String> {
        let mut tracks = Vec::new();
        for batch in ids.chunks(100) {
            let joined = batch
                .iter()
                .map(|id| urlencode(id))
                .collect::<Vec<_>>()
                .join(",");
            let result = self
                .get_result(&format!("/tracks?track-ids={joined}"))
                .await?;
            let list: Vec<YTrack> = serde_json::from_value(result).map_err(|e| e.to_string())?;
            tracks.extend(list.iter().map(map_track));
        }
        Ok(tracks)
    }

    pub async fn playlists(&self, uid: i64) -> Result<Vec<PlaylistDto>, String> {
        let result = self
            .get_result(&format!("/users/{uid}/playlists/list"))
            .await?;
        let raw: Vec<YPlaylist> = serde_json::from_value(result).map_err(|e| e.to_string())?;
        Ok(raw
            .into_iter()
            .map(|p| PlaylistDto {
                kind: p.kind,
                title: p.title.unwrap_or_else(|| "Без названия".to_string()),
                track_count: p.track_count.unwrap_or(0),
                cover_url: cover_url(&p.cover.and_then(|c| c.uri).or(p.og_image)),
                owner_uid: p.owner.and_then(|o| o.uid),
            })
            .collect())
    }

    pub async fn playlists_track_ids(
        &self,
        uid: i64,
        kinds: &str,
    ) -> Result<Vec<PlaylistTracksDto>, String> {
        let result = self
            .get_result(&format!("/users/{uid}/playlists?kinds={kinds}"))
            .await?;
        let items = result.as_array().cloned().unwrap_or_default();
        let mut out = Vec::new();
        for item in items {
            let kind = item.get("kind").and_then(|v| v.as_i64()).unwrap_or(0);
            let mut track_ids = Vec::new();
            if let Some(tracks) = item.get("tracks").and_then(|v| v.as_array()) {
                for entry in tracks {
                    let raw = entry
                        .get("id")
                        .or_else(|| entry.get("track").and_then(|t| t.get("id")));
                    let id = match raw {
                        Some(serde_json::Value::String(text)) => Some(text.clone()),
                        Some(serde_json::Value::Number(number)) => Some(number.to_string()),
                        _ => None,
                    };
                    if let Some(id) = id {
                        track_ids.push(id);
                    }
                }
            }
            out.push(PlaylistTracksDto { kind, track_ids });
        }
        Ok(out)
    }

    pub async fn playlist_tracks(&self, uid: i64, kind: i64) -> Result<Vec<TrackDto>, String> {
        let result = self
            .get_result(&format!("/users/{uid}/playlists/{kind}"))
            .await?;
        let full: YPlaylistFull = serde_json::from_value(result).map_err(|e| e.to_string())?;
        Ok(full
            .tracks
            .iter()
            .filter_map(|w| w.track.as_ref())
            .map(map_track)
            .collect())
    }

    async fn revision(&self, uid: i64, kind: i64) -> Result<i64, String> {
        let result = self
            .get_result(&format!("/users/{uid}/playlists/{kind}"))
            .await?;
        result
            .get("revision")
            .and_then(|v| v.as_i64())
            .ok_or_else(|| "Не удалось прочитать версию плейлиста".to_string())
    }

    async fn change_relative(&self, uid: i64, kind: i64, diff: &str) -> Result<bool, String> {
        let revision = self.revision(uid, kind).await?;
        self.commit_change(uid, kind, revision, diff).await
    }

    pub(super) async fn commit_change(
        &self,
        uid: i64,
        kind: i64,
        revision: i64,
        diff: &str,
    ) -> Result<bool, String> {
        let url = format!("{BASE}/users/{uid}/playlists/{kind}/change-relative");
        let resp = self
            .http
            .post(url)
            .header("Authorization", self.auth())
            .form(&[
                ("diff", diff.to_string()),
                ("revision", revision.to_string()),
            ])
            .send_checked("Данные Яндекс Музыки")
            .await
            .map_err(|e| e.to_string())?;
        // Never replay a positional mutation against a newer revision.
        match resp.status().as_u16() {
            200..=299 => Ok(true),
            409 | 412 => Err("Плейлист изменился. Обнови его и повтори действие".into()),
            status => {
                let reason = api_reason(&resp.text().await.unwrap_or_default());
                Err(format!("Не удалось изменить плейлист: {status}{reason}"))
            }
        }
    }

    pub async fn playlist_insert(
        &self,
        uid: i64,
        kind: i64,
        at: i64,
        track_id: &str,
        album_id: &str,
    ) -> Result<bool, String> {
        self.playlist_insert_many(uid, kind, at, &[(track_id.into(), album_id.into())], false)
            .await
    }

    pub async fn playlist_insert_many(
        &self,
        uid: i64,
        kind: i64,
        at: i64,
        tracks: &[(String, String)],
        require_empty: bool,
    ) -> Result<bool, String> {
        if tracks.is_empty() {
            return Err("Нет треков для добавления".into());
        }
        let entries: Vec<_> = tracks
            .iter()
            .map(|(id, album)| serde_json::json!({ "id": id, "albumId": album }))
            .collect();
        let diff = serde_json::json!([{
            "op": "insert",
            "at": at,
            "tracks": entries,
        }]);
        if require_empty {
            let snapshot = self
                .get_result(&format!("/users/{uid}/playlists/{kind}"))
                .await?;
            if snapshot["visibility"] != "private" {
                return Err("Для сохранения очереди плейлист должен быть приватным".into());
            }
            if !snapshot["tracks"].as_array().is_some_and(Vec::is_empty) {
                return Err("Плейлист уже содержит треки. Проверь его состав".into());
            }
            let revision = snapshot["revision"]
                .as_i64()
                .ok_or("Нет версии плейлиста")?;
            return self
                .commit_change(uid, kind, revision, &diff.to_string())
                .await;
        }
        self.change_relative(uid, kind, &diff.to_string()).await
    }

    pub async fn playlist_delete(
        &self,
        uid: i64,
        kind: i64,
        from: i64,
        track_id: &str,
    ) -> Result<bool, String> {
        let snapshot = self
            .get_result(&format!("/users/{uid}/playlists/{kind}"))
            .await?;
        let revision = snapshot["revision"]
            .as_i64()
            .ok_or("Нет версии плейлиста")?;
        let full: YPlaylistFull = serde_json::from_value(snapshot).map_err(|e| e.to_string())?;
        let matches = full
            .tracks
            .get(from as usize)
            .and_then(|row| row.track.as_ref())
            .is_some_and(|track| map_track(track).id == track_id);
        if !matches {
            return Err("Плейлист изменился. Обнови его перед удалением".into());
        }
        // Positions only, as the API documents: uploaded tracks have no album to send.
        let diff = serde_json::json!([{ "op": "delete", "from": from, "to": from + 1 }]);
        self.commit_change(uid, kind, revision, &diff.to_string())
            .await
    }

    pub async fn playlist_recommendations(
        &self,
        uid: i64,
        kind: i64,
    ) -> Result<Vec<TrackDto>, String> {
        let result = self
            .get_result(&format!("/users/{uid}/playlists/{kind}/recommendations"))
            .await?;
        let items = result
            .get("tracks")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        Ok(items
            .into_iter()
            .filter_map(|raw| serde_json::from_value::<YTrack>(raw).ok())
            .map(|track| map_track(&track))
            .collect())
    }

    pub async fn playlist_create(
        &self,
        uid: i64,
        title: &str,
        public: bool,
    ) -> Result<PlaylistDto, String> {
        let title = title.trim();
        if title.is_empty() {
            return Err("Укажи название плейлиста".to_string());
        }
        let visibility = if public { "public" } else { "private" };
        let result = self
            .post_form(
                &format!("/users/{uid}/playlists/create"),
                &[
                    ("title", title.to_string()),
                    ("visibility", visibility.to_string()),
                ],
            )
            .await?;
        let created: YPlaylist = serde_json::from_value(result).map_err(|e| e.to_string())?;
        Ok(PlaylistDto {
            kind: created.kind,
            title: created.title.unwrap_or_else(|| title.to_string()),
            track_count: created.track_count.unwrap_or(0),
            cover_url: cover_url(&created.cover.and_then(|c| c.uri).or(created.og_image)),
            owner_uid: created.owner.and_then(|o| o.uid),
        })
    }

    pub async fn playlist_rename(&self, uid: i64, kind: i64, title: &str) -> Result<bool, String> {
        let title = title.trim();
        if title.is_empty() {
            return Err("Название не может быть пустым".to_string());
        }
        self.post_form(
            &format!("/users/{uid}/playlists/{kind}/name"),
            &[("value", title.to_string())],
        )
        .await
        .map(|_| true)
    }

    pub async fn playlist_set_visibility(
        &self,
        uid: i64,
        kind: i64,
        public: bool,
    ) -> Result<bool, String> {
        let visibility = if public { "public" } else { "private" };
        self.post_form(
            &format!("/users/{uid}/playlists/{kind}/visibility"),
            &[("value", visibility.to_string())],
        )
        .await
        .map(|_| true)
    }

    pub async fn playlist_remove(&self, uid: i64, kind: i64) -> Result<bool, String> {
        self.post_form(&format!("/users/{uid}/playlists/{kind}/delete"), &[])
            .await
            .map(|_| true)
    }

    pub async fn playlist_clear(&self, uid: i64, kind: i64) -> Result<i64, String> {
        let snapshot = self.get_result(&format!("/users/{uid}/playlists/{kind}")).await?;
        let revision = snapshot["revision"].as_i64().ok_or("Нет версии плейлиста")?;
        let count = snapshot["tracks"].as_array().ok_or("Нет списка треков")?.len() as i64;
        if snapshot["trackCount"].as_i64().is_some_and(|total| total != count) {
            return Err("Плейлист загружен не полностью".into());
        }
        if count == 0 {
            return Ok(0);
        }
        let diff = serde_json::json!([{ "op": "delete", "from": 0, "to": count }]);
        self.commit_change(uid, kind, revision, &diff.to_string()).await?;
        Ok(count)
    }

    pub async fn playlist_move(
        &self,
        uid: i64,
        kind: i64,
        from: usize,
        to: usize,
        expected: &[String],
    ) -> Result<bool, String> {
        let snapshot = self
            .get_result(&format!("/users/{uid}/playlists/{kind}"))
            .await?;
        let revision = snapshot["revision"]
            .as_i64()
            .ok_or("Нет версии плейлиста")?;
        let full: YPlaylistFull = serde_json::from_value(snapshot).map_err(|e| e.to_string())?;
        let tracks: Vec<_> = full
            .tracks
            .iter()
            .filter_map(|row| row.track.as_ref())
            .map(map_track)
            .collect();
        if tracks.len() != full.tracks.len() || tracks.iter().map(|t| &t.id).ne(expected.iter()) {
            return Err("Плейлист изменился. Обнови его перед переносом".into());
        }
        let track = tracks.get(from).ok_or("Нет исходного трека")?;
        if to >= tracks.len() {
            return Err("Нет позиции для переноса".into());
        }
        if from == to {
            return Ok(true);
        }
        let diff = move_diff(
            from,
            to,
            &track.id,
            track.album_id.as_deref().unwrap_or(&track.id),
        );
        self.commit_change(uid, kind, revision, &diff.to_string())
            .await
    }
}

fn move_diff(from: usize, to: usize, id: &str, album: &str) -> serde_json::Value {
    let tracks = serde_json::json!([{ "id": id, "albumId": album }]);
    serde_json::json!([
        { "op": "delete", "from": from, "to": from + 1 },
        { "op": "insert", "at": to, "tracks": tracks }
    ])
}

fn rating_url(uid: i64, dislike: bool, action: &str) -> String {
    let bucket = if dislike { "dislikes" } else { "likes" };
    format!("{BASE}/users/{uid}/{bucket}/tracks/{action}")
}

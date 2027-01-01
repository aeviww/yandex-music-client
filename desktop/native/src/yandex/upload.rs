use super::*;
use crate::network::CheckedRequest;
use reqwest::multipart::{Form, Part};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Ticket {
    #[serde(alias = "post-target", alias = "post_target")]
    post_target: String,
    #[serde(alias = "ugc-track-id", alias = "ugc_track_id")]
    ugc_track_id: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum TicketResponse {
    Wrapped { result: Ticket },
    Direct(Ticket),
}

pub(crate) struct PreparedUpload {
    pub id: String,
    request: reqwest::RequestBuilder,
}

impl PreparedUpload {
    pub async fn send(self) -> Result<(), String> {
        let response = self
            .request
            .send()
            .await
            .map_err(|_| "Не удалось передать файл")?;
        if !response.status().is_success() {
            return Err(format!("Загрузка отклонена · {}", response.status()));
        }
        Ok(())
    }
}

fn playlist_ids(p: &serde_json::Value, uid: i64, kind: i64) -> Result<Vec<String>, String> {
    if uid <= 0
        || kind <= 0
        || p.pointer("/owner/uid")
            .or_else(|| p.get("uid"))
            .and_then(|v| v.as_i64())
            != Some(uid)
        || p["kind"].as_i64() != Some(kind)
    {
        return Err("Загрузка доступна только в свой плейлист".into());
    }
    let rows = p["tracks"].as_array().ok_or("Нет списка треков")?;
    Ok(rows
        .iter()
        .map(|t| {
            val_to_id(
                t.get("id")
                    .filter(|v| !v.is_null())
                    .unwrap_or(&t["track"]["id"]),
            )
        })
        .collect())
}

impl Yandex {
    fn upload_ticket_request(&self, uid: i64, kind: i64, name: &str) -> reqwest::RequestBuilder {
        self.http
            .post(format!("{BASE}/loader/upload-url"))
            .header("Authorization", self.auth())
            .header("X-Yandex-Music-Client", MUSIC_CLIENT)
            .header("Accept-Language", "ru")
            .query(&[
                ("uid", uid.to_string()),
                ("playlist-id", format!("{uid}:{kind}")),
                ("path", name.to_owned()),
                ("visibility", "private".into()),
            ])
    }
    fn upload_file_request(
        &self,
        ticket: &Ticket,
        name: String,
        data: Vec<u8>,
    ) -> reqwest::RequestBuilder {
        // The signed URL is used once, without the account credentials or redirects.
        let form = Form::new().part("file", Part::bytes(data).file_name(name));
        self.http
            .post(&ticket.post_target)
            .multipart(form)
            .timeout(Duration::from_secs(180))
    }

    pub(crate) async fn prepare_user_upload(
        &self,
        uid: i64,
        kind: i64,
        name: String,
        data: Vec<u8>,
    ) -> Result<PreparedUpload, String> {
        let response = self
            .upload_ticket_request(uid, kind, &name)
            .send()
            .await
            .map_err(|_| "Не удалось получить адрес загрузки")?;
        if !response.status().is_success() {
            return Err(format!("Загрузка недоступна · {}", response.status()));
        }
        let ticket = match response
            .json::<TicketResponse>()
            .await
            .map_err(|_| "Яндекс не выдал адрес или ID загрузки")?
        {
            TicketResponse::Wrapped { result } => result,
            TicketResponse::Direct(ticket) => ticket,
        };
        if ticket.post_target.trim().is_empty() || ticket.ugc_track_id.trim().is_empty() {
            return Err("Яндекс не выдал адрес или ID загрузки".into());
        }
        crate::network::network_access(ticket.post_target.clone(), "Загрузка трека Яндекса".into())
            .await?;
        Ok(PreparedUpload {
            request: self.upload_file_request(&ticket, name, data),
            id: ticket.ugc_track_id,
        })
    }

    /// Changes the artist and title of the user's own uploaded track.
    pub(crate) async fn ugc_track_change(
        &self,
        track_id: &str,
        artist: &str,
        title: &str,
    ) -> Result<(), String> {
        let (artist, title) = (artist.trim(), title.trim());
        if track_id.is_empty() || artist.is_empty() || title.is_empty() {
            return Err("Укажи название и исполнителя".into());
        }
        let resp = self
            .http
            .post(format!("{BASE}/ugc/tracks/{}/change", urlencode(track_id)))
            .header("Authorization", self.auth())
            .header("X-Yandex-Music-Client", MUSIC_CLIENT)
            .header("Accept-Language", "ru")
            .json(&serde_json::json!({ "artist": artist, "title": title }))
            .send_checked("Данные Яндекс Музыки")
            .await?;
        match resp.status().as_u16() {
            200..=299 => Ok(()),
            401 => Err("Невалидный токен Яндекс Музыки".into()),
            403 => Err("Изменить можно только свой загруженный трек".into()),
            404 => Err("Трек не найден в Яндекс Музыке".into()),
            status => {
                let reason = api_reason(&resp.text().await.unwrap_or_default());
                Err(format!("Не удалось изменить трек: {status}{reason}"))
            }
        }
    }

    pub(crate) async fn upload_user_track(
        &self,
        uid: i64,
        kind: i64,
        path: PathBuf,
    ) -> Result<Vec<TrackDto>, String> {
        let endpoint = format!("/users/{uid}/playlists/{kind}");
        let before = playlist_ids(&self.get_result(&endpoint).await?, uid, kind)?;
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or("Проверь имя файла")?
            .to_owned();
        let data = tokio::task::spawn_blocking(move || {
            use std::io::Read;
            const MAX: u64 = 250 * 1024 * 1024;
            let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
            let meta = file.metadata().map_err(|e| e.to_string())?;
            if !meta.is_file() || meta.len() == 0 || meta.len() > MAX {
                return Err("Выбери аудиофайл до 250 МБ".to_owned());
            }
            let mut data = Vec::with_capacity(meta.len() as usize);
            file.take(MAX + 1)
                .read_to_end(&mut data)
                .map_err(|e| e.to_string())?;
            if data.len() as u64 != meta.len() {
                return Err("Размер файла изменился".into());
            }
            lofty::probe::Probe::new(std::io::Cursor::new(&data))
                .guess_file_type()
                .map_err(|e| e.to_string())?
                .read()
                .map_err(|_| "Не удалось прочитать аудиофайл".to_string())?;
            Ok(data)
        })
        .await
        .map_err(|e| e.to_string())??;
        let upload = self.prepare_user_upload(uid, kind, name, data).await?;
        let id = upload.id.clone();
        if before.contains(&id) {
            return Err("Нет нового ID трека".into());
        }
        upload.send().await?;
        // The loader inserts into the target playlist itself. Do not insert again.
        for _ in 0..30 {
            tokio::time::sleep(Duration::from_secs(2)).await;
            let p = self.get_result(&endpoint).await?;
            if playlist_ids(&p, uid, kind)?.contains(&id) {
                let full: YPlaylistFull = serde_json::from_value(p).map_err(|e| e.to_string())?;
                let rows: Vec<_> = full
                    .tracks
                    .iter()
                    .filter_map(|row| row.track.as_ref().map(map_track))
                    .collect();
                if rows.iter().any(|t| t.id == id) {
                    return Ok(rows);
                }
            }
        }
        Err("Файл отправлен. Яндекс ещё не подтвердил добавление. Обнови плейлист позже.".into())
    }
}

#[test]
fn upload_ticket_accepts_raw_and_wrapped_api_keys() {
    for (target_key, id_key) in [
        ("post-target", "ugc-track-id"),
        ("postTarget", "ugcTrackId"),
    ] {
        let ticket =
            serde_json::json!({ (target_key): "https://upload.yandex.net/test", (id_key): "id" });
        for value in [ticket.clone(), serde_json::json!({ "result": ticket })] {
            let parsed = match serde_json::from_value::<TicketResponse>(value).unwrap() {
                TicketResponse::Wrapped { result } => result,
                TicketResponse::Direct(ticket) => ticket,
            };
            assert_eq!(parsed.post_target, "https://upload.yandex.net/test");
            assert_eq!(parsed.ugc_track_id, "id");
        }
    }
}

#[test]
fn upload_only_to_owned_playlist() {
    let p = serde_json::json!({"owner":{"uid":17},"kind":20,"tracks":[{"id":7},{"track":{"id":"user:1"}}]});
    assert_eq!(playlist_ids(&p, 17, 20).unwrap(), ["7", "user:1"]);
    assert!(playlist_ids(&p, 18, 20).is_err());
    assert!(playlist_ids(&p, 17, 21).is_err());
}

#[test]
fn yandex_upload_requests_keep_credentials_on_api_host() {
    let api = Yandex::new("test-token");
    let file = "Трек & 1.mp3";
    let request = api.upload_ticket_request(7, 11, file).build().unwrap();
    assert_eq!(request.method(), reqwest::Method::POST);
    assert_eq!(request.url().host_str(), Some("api.music.yandex.net"));
    assert_eq!(request.url().path(), "/loader/upload-url");
    assert_eq!(request.headers()["authorization"], "OAuth test-token");
    let params: std::collections::HashMap<_, _> = request.url().query_pairs().collect();
    assert_eq!(params["uid"], "7");
    assert_eq!(params["playlist-id"], "7:11");
    assert_eq!(params["path"], file);
    assert_eq!(params["visibility"], "private");
    let t: Ticket = serde_json::from_str(
        r#"{"ugcTrackId":"id","postTarget":"https://upload.yandex.net/test"}"#,
    )
    .unwrap();
    let upload = api
        .upload_file_request(&t, file.into(), vec![1, 2, 3])
        .build()
        .unwrap();
    assert_eq!(upload.url().as_str(), t.post_target);
    assert!(!upload.headers().contains_key("authorization"));
    assert!(upload.headers()["content-type"]
        .to_str()
        .unwrap()
        .starts_with("multipart/form-data;"));
}

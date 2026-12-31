use super::*;
use crate::{
    network,
    yandex::{val_to_id, BASE, MUSIC_CLIENT},
};
use reqwest::multipart::{Form, Part};
use serde_json::{json, Value};
use std::path::Path;

fn owner(value: &Value, uid: i64) -> Result<(), String> {
    let id = value
        .pointer("/owner/uid")
        .or_else(|| value.get("uid"))
        .and_then(Value::as_i64);
    if uid <= 0 || id != Some(uid) {
        return Err("Не подтверждён владелец плейлиста".into());
    }
    Ok(())
}
fn parse(value: &Value, uid: i64, kind: Kind) -> Result<Snapshot, String> {
    owner(value, uid)?;
    if kind.is_some() && value["kind"].as_i64() != kind {
        return Err(CONFLICT.into());
    }
    let tracks = value["tracks"].as_array().ok_or("Нет списка треков")?;
    if value["trackCount"]
        .as_u64()
        .is_some_and(|n| n != tracks.len() as u64)
    {
        return Err("Яндекс вернул неполный плейлист".into());
    }
    let mut items = Vec::new();
    for row in tracks {
        let id = val_to_id(&row["id"]);
        let id = if id.is_empty() {
            val_to_id(&row["track"]["id"])
        } else {
            id
        };
        if id.is_empty() {
            return Err("Нет ID трека".into());
        }
        let mut album = val_to_id(&row["albumId"]);
        if album.is_empty() {
            album = val_to_id(&row["track"]["albums"][0]["id"])
        }
        items.push(Item { id, album });
    }
    Ok(Snapshot {
        items,
        revision: value["revision"].as_i64().ok_or("Нет ревизии")?,
        uuid: value["playlistUuid"].as_str().map(str::to_owned),
    })
}

pub struct Remote<'a> {
    pub api: &'a Yandex,
    pub uid: i64,
    pub kind: Kind,
}
impl Remote<'_> {
    async fn upload_kind(&self, s: &Snapshot) -> Result<i64, String> {
        if let Some(k) = self.kind {
            return Ok(k);
        }
        // «Мне нравится» is playlist 3 for every account; ask by UUID when the server gives one.
        let path = match s.uuid.as_deref().filter(|v| !v.is_empty()) {
            Some(uuid) => format!("/playlist/{}", urlencode(uuid)),
            None => format!("/users/{}/playlists/3", self.uid),
        };
        let p = self.api.get_result(&path).await?;
        owner(&p, self.uid)?;
        p["kind"]
            .as_i64()
            .filter(|k| *k > 0)
            .ok_or("Нет номера плейлиста коллекции".into())
    }
    pub async fn prepare(&self, s: &Snapshot, path: &Path) -> Result<Upload, String> {
        let kind = self.upload_kind(s).await?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("Нет имени файла")?
            .to_owned();
        let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
        let meta = file.metadata().map_err(|e| e.to_string())?;
        if !meta.is_file() || meta.len() == 0 || meta.len() > 250 * 1024 * 1024 {
            return Err("Выбери непустой аудиофайл до 250 МБ".into());
        }
        let bytes = tokio::task::spawn_blocking(move || {
            use std::io::Read;
            let mut data = Vec::new();
            file.take(meta.len())
                .read_to_end(&mut data)
                .map_err(|e| e.to_string())?;
            if data.len() as u64 != meta.len() {
                return Err("Файл изменился".to_string());
            }
            let decoder = lofty::probe::Probe::new(std::io::Cursor::new(data.as_slice()))
                .guess_file_type()
                .map_err(|e| e.to_string())?
                .read()
                .map_err(|_| "Не удалось прочитать аудио".to_string())?;
            drop(decoder);
            Ok(data)
        })
        .await
        .map_err(|e| e.to_string())??;
        let resp = self
            .api
            .http
            .post(format!("{BASE}/loader/upload-url"))
            .header("Authorization", self.api.auth())
            .header("X-Yandex-Music-Client", MUSIC_CLIENT)
            .query(&[
                ("uid", self.uid.to_string()),
                ("playlist-id", format!("{}:{kind}", self.uid)),
                ("path", name.clone()),
                ("visibility", "private".into()),
            ])
            .send()
            .await
            .map_err(|_| "Не удалось получить адрес загрузки")?;
        if !resp.status().is_success() {
            return Err(format!("Загрузка недоступна · {}", resp.status()));
        }
        let body: Value = resp
            .json()
            .await
            .map_err(|_| "Некорректный ответ загрузчика")?;
        let data = &body["result"];
        let target = data["postTarget"]
            .as_str()
            .ok_or("Нет адреса загрузки")?
            .to_owned();
        network::network_access(target.clone(), "Загрузка трека Яндекса".into()).await?;
        let id = data["ugcTrackId"]
            .as_str()
            .filter(|id| !id.is_empty())
            .ok_or("Нет ID загружаемого трека")?
            .to_owned();
        let form = Form::new().part("file", Part::bytes(bytes).file_name(name));
        Ok(Upload {
            id,
            request: self
                .api
                .http
                .post(target)
                .multipart(form)
                .timeout(Duration::from_secs(180)),
        })
    }
}
pub struct Upload {
    pub id: String,
    request: reqwest::RequestBuilder,
}
impl Upload {
    pub async fn send(self) -> Result<(), String> {
        // The signed postTarget must never receive the account OAuth header.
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
fn diff(op: &Edit) -> Value {
    let delete = |i: usize| json!({"op":"delete","from":i,"to":i+1});
    let insert = |i: usize, t: &Item| json!({"op":"insert","at":i,"tracks":[{"id":t.id,"albumId":if t.album.is_empty(){&t.id}else{&t.album}}]});
    match op {
        Edit::Add(at, t) => json!([insert(*at, t)]),
        Edit::Remove(at, _) => json!([delete(*at)]),
        Edit::Move(from, to, t) => json!([delete(*from), insert(*to, t)]),
    }
}
impl Store for Remote<'_> {
    async fn read(&self) -> Result<Snapshot, String> {
        let uid = self.uid;
        match self.kind {
            Some(k) => parse(
                &self
                    .api
                    .get_result(&format!("/users/{uid}/playlists/{k}"))
                    .await?,
                uid,
                self.kind,
            ),
            None => parse(
                &self
                    .api
                    .get_result(&format!("/users/{uid}/likes/tracks"))
                    .await?["library"],
                uid,
                None,
            ),
        }
    }
    async fn write(&self, revision: i64, op: Edit) -> Result<(), String> {
        let uid = self.uid;
        if let Some(k) = self.kind {
            self.api
                .post_form(
                    &format!("/users/{uid}/playlists/{k}/change"),
                    &[
                        ("kind", k.to_string()),
                        ("revision", revision.to_string()),
                        ("diff", diff(&op).to_string()),
                    ],
                )
                .await?;
        } else {
            let (action, t) = match op {
                Edit::Add(_, t) => ("add-multiple", t),
                Edit::Remove(_, t) => ("remove", t),
                Edit::Move(..) => return Err("Порядок лайков задаёт Яндекс".into()),
            };
            self.api
                .post_form(
                    &format!("/users/{uid}/likes/tracks/{action}"),
                    &[("track-ids", t.id)],
                )
                .await?;
        }
        Ok(())
    }
}

fn playable(data: &Value, id: &str) -> bool {
    data.as_array().is_some_and(|tracks| {
        tracks.iter().any(|t| {
            val_to_id(&t["id"]) == id
                && t["error"].is_null()
                && t["available"] != false
                && match t["state"].as_str() {
                    Some(state) => state.eq_ignore_ascii_case("playable"),
                    None => t["available"] == true,
                }
        })
    })
}
impl Remote<'_> {
    pub async fn ready(&self, id: &str) -> Result<bool, String> {
        let result = self
            .api
            .post_form("/tracks", &[("track-ids", id.to_owned())])
            .await?;
        Ok(playable(&result, id))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_incomplete_and_foreign_playlists() {
        let mut p = json!({"owner":{"uid":17},"kind":9,"revision":88,"trackCount":2,"tracks":[{"id":123,"albumId":"45"},{"track":{"id":"user:1"}}]});
        assert!(parse(&p, 18, Some(9)).is_err());
        assert!(parse(&p, 17, Some(8)).is_err());
        let s = parse(&p, 17, Some(9)).unwrap();
        assert_eq!(s.items[1].id, "user:1");
        assert_eq!(
            diff(&Edit::Add(1, s.items[0].clone())),
            json!([{"op":"insert","at":1,"tracks":[{"id":"123","albumId":"45"}]}])
        );
        p["trackCount"] = json!(4);
        assert!(parse(&p, 17, Some(9)).is_err())
    }
    #[test]
    fn upload_must_be_playable() {
        assert!(!playable(
            &json!([{"id":"a","state":"processing","available":true}]),
            "a"
        ));
        assert!(!playable(
            &json!([{"id":"a","state":"playable","available":false}]),
            "a"
        ));
        assert!(!playable(&json!([{"id":"b","state":"playable"}]), "a"));
        assert!(playable(&json!([{"id":"a","state":"playable"}]), "a"));
    }
}

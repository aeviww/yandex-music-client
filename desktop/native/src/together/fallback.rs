use super::{relay::media, sync::catalog_id, RoomInfo, Transport};
use crate::App;
use futures_util::future::{AbortHandle, Abortable};
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

const LOCAL_PREFIX: &str = "local:room-source:";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(200);

pub(super) fn local_alias(serial: u64) -> String {
    format!("{LOCAL_PREFIX}{serial}")
}

pub(crate) fn is_local_alias(id: &str) -> bool {
    id.strip_prefix(LOCAL_PREFIX)
        .is_some_and(|serial| serial.parse::<u64>().is_ok())
}

#[derive(Default)]
pub(super) struct Fallback {
    target: Option<Target>,
    transfer: Option<AbortHandle>,
    upload: Option<Upload>,
    generation: u64,
    upload_generation: u64,
    pub(super) status: Option<String>,
}

struct Target {
    host: u64,
    id: String,
    position: i64,
    paused: bool,
    updated: Instant,
    requested: Option<Instant>,
    audio: Option<Arc<[u8]>>,
    hash: Option<String>,
}

struct Upload {
    abort: AbortHandle,
    serial: u64,
    folder: String,
    recipients: HashSet<u64>,
}

impl Fallback {
    pub(super) fn transferred_local(&self, id: &str, title: &str) -> Option<super::mp3::SharedMp3> {
        if !is_local_alias(id) {
            return None;
        }
        let target = self.target.as_ref().filter(|target| target.id == id)?;
        Some(super::mp3::SharedMp3 {
            id: target.hash.clone()?,
            title: title.into(),
        })
    }

    pub(super) fn clear_target(&mut self) {
        self.generation += 1;
        self.target = None;
        self.status = None;
        if let Some(transfer) = self.transfer.take() {
            transfer.abort();
        }
    }

    pub(super) fn cancel_stale_upload(&mut self, serial: u64, folder: Option<&str>) {
        if self
            .upload
            .as_ref()
            .is_some_and(|upload| upload.serial != serial || folder != Some(upload.folder.as_str()))
        {
            if let Some(upload) = self.upload.take() {
                upload.abort.abort();
            }
        }
    }
}

impl Drop for Fallback {
    fn drop(&mut self) {
        self.clear_target();
        self.cancel_stale_upload(0, None);
    }
}

impl App {
    pub(crate) fn fallback_audio(&self, id: &str) -> Option<Arc<[u8]>> {
        self.together
            .fallback
            .target
            .as_ref()
            .filter(|target| target.id == id)?
            .audio
            .clone()
    }

    pub(crate) fn fallback_status(&self) -> Option<&str> {
        self.together.fallback.status.as_deref()
    }

    pub(super) fn follow_fallback(&mut self, id: &str, position: i64, paused: bool) -> bool {
        let Some(room) = self
            .together
            .room()
            .filter(|room| room.connected && !room.is_host && room.lan_port.is_none())
        else {
            return false;
        };
        let fallback = &mut self.together.fallback;
        if fallback
            .target
            .as_ref()
            .is_none_or(|target| target.id != id || target.host != room.host)
        {
            fallback.clear_target();
            fallback.target = Some(Target {
                host: room.host,
                id: id.into(),
                position,
                paused,
                updated: Instant::now(),
                requested: None,
                audio: None,
                hash: None,
            });
        }
        let target = fallback.target.as_mut().expect("target was set");
        target.position = position;
        target.paused = paused;
        target.updated = Instant::now();
        if target
            .requested
            .is_some_and(|at| at.elapsed() >= REQUEST_TIMEOUT)
            && fallback.status.as_deref() == Some("Запрашиваем MP3 у ведущего…")
        {
            fallback.status = Some("Ведущий не ответил на запрос MP3".into());
        }
        target.requested.is_some() && self.player.sink.is_none()
    }

    pub(crate) fn request_room_fallback(&mut self, id: &str) -> bool {
        let Some(room) = self
            .together
            .room()
            .filter(|room| room.connected && !room.is_host && room.lan_port.is_none())
        else {
            return false;
        };
        let Some(target) =
            self.together.fallback.target.as_ref().filter(|target| {
                target.id == id && target.host == room.host && target.audio.is_none()
            })
        else {
            return false;
        };
        if target.requested.is_some() {
            return true;
        }
        if self
            .together
            .send(json!({"kind":"media-request","trackId":id}))
            .is_err()
        {
            return false;
        }
        self.together.fallback.target.as_mut().unwrap().requested = Some(Instant::now());
        self.together.fallback.status = Some("Запрашиваем MP3 у ведущего…".into());
        true
    }

    pub(super) fn on_fallback_message(&mut self, from: u64, room: &RoomInfo, payload: &Value) {
        let Some(Transport::Relay(relay)) = self.together.transport.as_ref() else {
            return;
        };
        let relay = relay.clone();
        let Some(id) = payload["trackId"]
            .as_str()
            .filter(|id| catalog_id(id) || is_local_alias(id))
        else {
            return;
        };
        let epoch = self.together.epoch;
        match payload["kind"].as_str() {
            Some("media-request")
                if room.is_host
                    && from != room.self_id
                    && room.peers.iter().any(|peer| peer.id == from) =>
            {
                let serial = self.player.serial;
                let local = self.current().and_then(|current| {
                    if current.id == id {
                        Some(None)
                    } else if is_local_alias(id) && id == local_alias(serial) {
                        current
                            .id
                            .strip_prefix("local:")
                            .map(|path| Some(PathBuf::from(path)))
                    } else {
                        None
                    }
                });
                let Some(local) = local else { return };
                let folder = self.prefs.folder.clone();
                let authorized = self.prefs.together.share_local_mp3 && !folder.is_empty();
                let fallback = &mut self.together.fallback;
                fallback.cancel_stale_upload(serial, authorized.then_some(folder.as_str()));
                if !authorized {
                    self.send_media_ready(
                        from,
                        id,
                        Err("У ведущего нет доступной копии MP3".into()),
                    );
                    return;
                }
                if let Some(upload) = &mut fallback.upload {
                    upload.recipients.insert(from);
                    return;
                }
                let (abort, registration) = AbortHandle::new_pair();
                fallback.upload_generation += 1;
                let upload_generation = fallback.upload_generation;
                fallback.upload = Some(Upload {
                    abort,
                    serial,
                    folder: folder.clone(),
                    recipients: HashSet::from([from]),
                });
                let id = id.to_owned();
                let lookup_id = id.clone();
                let expected_folder = folder.clone();
                self.task(
                    async move {
                        Abortable::new(
                            async {
                                let path = tokio::task::spawn_blocking(move || {
                                    library_file(&folder, &lookup_id, local)
                                })
                                .await
                                .map_err(|_| "Не удалось проверить папку с музыкой")?
                                .ok_or("У ведущего нет доступной копии MP3")?;
                                media::upload(&relay, path).await
                            },
                            registration,
                        )
                        .await
                        .map_err(|_| "Передача MP3 отменена".to_owned())?
                    },
                    move |app, result| {
                        if app.together.epoch != epoch
                            || app.together.fallback.upload_generation != upload_generation
                            || app
                                .together
                                .fallback
                                .upload
                                .as_ref()
                                .is_none_or(|upload| upload.serial != serial)
                        {
                            return;
                        }
                        let upload = app.together.fallback.upload.take().unwrap();
                        if app.player.serial == serial
                            && app.prefs.together.share_local_mp3
                            && app.prefs.folder == expected_folder
                            && app.together.room().is_some_and(|room| room.is_host)
                        {
                            for peer in upload.recipients {
                                app.send_media_ready(peer, &id, result.clone());
                            }
                        }
                    },
                );
            }
            Some("media-ready")
                if !room.is_host
                    && from == room.host
                    && payload["to"].as_u64() == Some(room.self_id) =>
            {
                let fallback = &mut self.together.fallback;
                if fallback.transfer.is_some()
                    || !fallback.target.as_ref().is_some_and(|target| {
                        target.id == id
                            && target.host == from
                            && target.requested.is_some()
                            && target.audio.is_none()
                    })
                {
                    return;
                }
                let Some(hash) = payload["id"].as_str().filter(|hash| media::valid_id(hash)) else {
                    fallback.status = Some("У ведущего нет доступной копии MP3".into());
                    return;
                };
                let hash = hash.to_owned();
                let id = id.to_owned();
                let (abort, registration) = AbortHandle::new_pair();
                fallback.transfer = Some(abort);
                fallback.status = Some("Загружаем MP3 комнаты…".into());
                let generation = fallback.generation;
                self.task(
                    async move {
                        let bytes = Abortable::new(media::download(&relay, &hash), registration)
                            .await
                            .map_err(|_| "Загрузка MP3 отменена".to_owned())??;
                        Ok((hash, bytes))
                    },
                    move |app, result| {
                        let fallback = &mut app.together.fallback;
                        if app.together.epoch != epoch || fallback.generation != generation {
                            return;
                        }
                        fallback.transfer = None;
                        if !app
                            .together
                            .room()
                            .is_some_and(|room| room.connected && room.host == from)
                            || !app.current().is_some_and(|track| track.id == id)
                        {
                            return;
                        }
                        let fallback = &mut app.together.fallback;
                        match result {
                            Ok((hash, bytes)) => {
                                fallback.status = None;
                                let target =
                                    fallback.target.as_mut().expect("active fallback request");
                                target.audio = Some(bytes);
                                target.hash = Some(hash);
                                target.requested = None;
                                let lag = if target.paused {
                                    0
                                } else {
                                    target.updated.elapsed().as_millis() as i64
                                };
                                let (position, paused) =
                                    (target.position.saturating_add(lag), target.paused);
                                app.play_at(app.player.index, position, paused);
                            }
                            Err(error) => fallback.status = Some(error),
                        }
                    },
                );
            }
            _ => {}
        }
    }

    fn send_media_ready(&self, peer: u64, id: &str, result: Result<String, String>) {
        let common = json!({"kind":"media-ready","to":peer,"trackId":id});
        let mut payload = common;
        match result {
            Ok(hash) => payload["id"] = hash.into(),
            Err(error) => payload["error"] = error.into(),
        }
        let _ = self.together.send(payload);
    }
}

fn library_file(folder: &str, id: &str, local: Option<PathBuf>) -> Option<PathBuf> {
    let root = Path::new(folder).canonicalize().ok()?;
    let allowed = |path: &Path| {
        let path = path.canonicalize().ok()?;
        (path.starts_with(&root)
            && path.is_file()
            && path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("mp3")))
        .then_some(path)
    };
    if let Some(local) = local {
        return allowed(&local);
    }
    let marker = format!("[{}]", id.split(':').next()?);
    walkdir::WalkDir::new(&root)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| {
            entry
                .path()
                .file_stem()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with(&marker))
        })
        .find_map(|entry| allowed(entry.path()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restricts_fallback_to_matching_mp3_in_configured_library() {
        let dir = tempfile::tempdir().unwrap();
        let library = dir.path().join("music");
        std::fs::create_dir(&library).unwrap();
        let track = library.join("Song [42].MP3");
        std::fs::write(&track, []).unwrap();
        let external = dir.path().join("Outside [42].mp3");
        std::fs::write(&external, []).unwrap();
        let path = library.to_str().unwrap();
        assert_eq!(library_file(path, "42:11", None), track.canonicalize().ok());
        assert_eq!(
            library_file(path, "42", Some(track.clone())),
            track.canonicalize().ok()
        );
        assert_eq!(library_file(path, "4", None), None);
        assert_eq!(library_file(path, "42", Some(external)), None);
    }
}

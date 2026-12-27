mod protocol;
use protocol::{handshake, push, send_activity, Connection};
use crate::{music::artist, App};
use eframe::egui::Context;
use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::watch;

const CLIENT_ID: &str = "1532382113821753354";
#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
pub(crate) struct DiscordPrefs {
    pub enabled: bool,
    pub application_id: String,
    pub details: String,
    pub state: String,
    pub button: String,
    pub native_button: bool,
    pub artwork: bool,
    pub time: bool,
}

impl Default for DiscordPrefs {
    fn default() -> Self {
        Self {
            enabled: true,
            application_id: CLIENT_ID.into(),
            details: "{title}".into(),
            state: "{artist}".into(),
            button: "Слушать в Яндекс Музыке".into(),
            native_button: true,
            artwork: true,
            time: true,
        }
    }
}

impl DiscordPrefs {
    pub fn client_id(&self) -> &str {
        let id = self.application_id.trim();
        if id.is_empty() {
            CLIENT_ID
        } else {
            id
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct Status {
    pub connected: bool,
    pub user: Option<String>,
    pub error: Option<String>,
}

#[derive(Default)]
pub(crate) struct Discord {
    worker: Option<(watch::Sender<Request>, watch::Receiver<Status>)>,
    pub reconnect: u64,
    pub republish: u64,
    pub validation: Option<Result<String, String>>,
    pub validating: bool,
}

#[derive(Clone, Default, PartialEq)]
struct Request {
    activity: Option<PresencePayload>,
    reconnect: u64,
    republish: u64,
}

impl Discord {
    pub fn status(&self) -> Status {
        self.worker
            .as_ref()
            .map(|(_, rx)| rx.borrow().clone())
            .unwrap_or_default()
    }

    fn update(&mut self, ctx: &Context, request: Request) {
        if self.worker.is_none() && request.activity.is_some() {
            let (send, receive) = watch::channel(Request::default());
            let (status, ui) = watch::channel(Status::default());
            tokio::spawn(publish(receive, status, ctx.clone()));
            self.worker = Some((send, ui));
        }
        if let Some((send, _)) = &self.worker {
            send.send_if_modified(|previous| {
                if *previous == request {
                    return false;
                }
                *previous = request;
                true
            });
        }
    }
}

async fn publish(
    mut requests: watch::Receiver<Request>,
    status: watch::Sender<Status>,
    ctx: Context,
) {
    let mut pipe: Option<Connection> = None;
    let mut last = None;
    let mut refresh = tokio::time::interval(Duration::from_secs(5));
    refresh.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        let forced = tokio::select! {
            changed = requests.changed() => {
                if changed.is_err() { break; }
                false
            }
            _ = refresh.tick() => true,
        };
        let request = requests.borrow_and_update().clone();
        let reconnect = last
            .as_ref()
            .is_some_and(|last: &Request| last.reconnect != request.reconnect);
        let connected = pipe.is_some();
        if !forced
            && !reconnect
            && (last.as_ref() == Some(&request)
                || (!connected && request.activity.is_some() && last.is_some()))
        {
            continue;
        }
        let mut next = Status::default();
        match request.activity.as_ref() {
            Some(payload) => {
                if reconnect
                    || pipe
                        .as_ref()
                        .is_some_and(|old| old.application_id != payload.application_id)
                {
                    if let Some(mut old) = pipe.take() {
                        let _ = send_activity(&mut old, None).await;
                    }
                }
                let result = async {
                    if !payload.application_id.bytes().all(|c| c.is_ascii_digit()) {
                        return Err("Application ID должен состоять только из цифр".into());
                    }
                    if pipe.is_none() {
                        pipe = Some(handshake(&payload.application_id).await?);
                    }
                    let connection = pipe.as_mut().expect("Discord connection");
                    push(connection, payload).await?;
                    Ok(connection.user.clone())
                }
                .await;
                match result {
                    Ok(user) => {
                        next.connected = true;
                        next.user = user;
                    }
                    Err(error) => {
                        pipe = None;
                        next.error = Some(error);
                    }
                }
                // Refresh a steady activity infrequently, while still retrying a failed connection.
                if next.connected && forced && last.as_ref() == Some(&request) {
                    refresh.reset_after(Duration::from_secs(30));
                }
            }
            None => {
                if let Some(mut old) = pipe.take() {
                    let _ = send_activity(&mut old, None).await;
                }
            }
        }
        last = request.activity.is_some().then_some(request);
        status.send_replace(next);
        ctx.request_repaint();
    }
    if let Some(mut pipe) = pipe {
        let _ = send_activity(&mut pipe, None).await;
    }
}

impl App {
    pub(crate) fn update_discord(&mut self, ctx: &Context) {
        if !self.native_window {
            return;
        }
        let prefs = &self.prefs.discord;
        let activity = self
            .current()
            .filter(|track| {
                prefs.enabled
                    && !self.login
                    && !self.tray.quitting
                    && !crate::together::is_room_file(&track.id)
            })
            .map(|track| {
                let artists = artist(track);
                let album = track.album_title.as_deref().unwrap_or(&track.title);
                let template = |text: &str| {
                    text.replace("{title}", &track.title)
                        .replace("{artist}", &artists)
                        .replace("{album}", album)
                };
                let line = |text: &str, fallback: &str| {
                    let text = if text.trim().is_empty() {
                        fallback
                    } else {
                        text.trim()
                    };
                    let text = if text.is_empty() {
                        "Яндекс Музыка"
                    } else {
                        text
                    };
                    if text.chars().count() == 1 {
                        format!("{text} ")
                    } else {
                        text.to_owned()
                    }
                };
                let duration = track.duration_ms.unwrap_or_default();
                let position = self.pos().clamp(0, duration.max(0));
                let now = chrono::Utc::now().timestamp_millis();
                let timed = prefs.time && self.playing() && duration > 0;
                let (party_id, party_size) = self.together.discord_party().unzip();
                PresencePayload {
                    application_id: prefs.client_id().to_owned(),
                    details: line(&template(&prefs.details), &track.title),
                    state: line(&template(&prefs.state), &artists),
                    album: album.to_owned(),
                    cover_url: prefs
                        .artwork
                        .then(|| {
                            track.cover_url.as_deref().map(|url| {
                                if url.starts_with("//") {
                                    format!("https:{url}")
                                } else {
                                    url.replacen("http://", "https://", 1)
                                }
                            })
                        })
                        .flatten(),
                    track_url: if track.id.starts_with("local:") {
                        String::new()
                    } else {
                        format!(
                            "https://music.yandex.ru/track/{}",
                            crate::yandex::urlencode(&track.id)
                        )
                    },
                    button_label: line(&prefs.button, "Слушать в Яндекс Музыке"),
                    native_button: prefs.native_button,
                    started_at: timed.then(|| ((now - position + 1000) / 2000) * 2),
                    ends_at: timed.then(|| ((now - position + duration + 1000) / 2000) * 2),
                    party_id,
                    party_size,
                    party_max: party_size.map(|size| size.max(2)),
                }
            });
        self.discord.update(
            ctx,
            Request {
                activity,
                reconnect: self.discord.reconnect,
                republish: self.discord.republish,
            },
        );
    }
}

#[derive(Clone, PartialEq)]
struct PresencePayload {
    pub application_id: String,
    pub details: String,
    pub state: String,
    pub album: String,
    pub cover_url: Option<String>,
    pub track_url: String,
    pub button_label: String,
    pub native_button: bool,
    pub started_at: Option<i64>,
    pub ends_at: Option<i64>,
    pub party_id: Option<String>,
    pub party_size: Option<u32>,
    pub party_max: Option<u32>,
}

pub async fn validate_discord_app(application_id: String) -> Result<String, String> {
    let id = application_id.trim().to_string();
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
        return Err("Application ID должен состоять только из цифр".to_string());
    }

    let url = format!(
        "{}://discord.com/api/v10/oauth2/applications/{id}/rpc",
        "https"
    );

    let client = match crate::network::builder()
        .connect_timeout(Duration::from_secs(2))
        .timeout(Duration::from_secs(3))
        .build()
    {
        Ok(c) => c,
        Err(e) => return Err(format!("Ошибка инициализации HTTP: {e}")),
    };

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Серверы Discord недоступны (возможна блокировка сети): {e}"))?;

    if res.status().as_u16() == 404 {
        return Err(
            "Приложения с таким Application ID не существует. Создай своё на discord.com/developers/applications и вставь его ID."
                .to_string(),
        );
    }

    if !res.status().is_success() {
        return Err(format!("Discord ответил {}", res.status().as_u16()));
    }

    let body: serde_json::Value = res.json().await.map_err(|e| e.to_string())?;
    Ok(body
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("Discord app")
        .to_string())
}

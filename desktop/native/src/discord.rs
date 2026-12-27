use crate::{music::artist, App};
use eframe::egui::Context;
use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::watch;

#[cfg(windows)]
use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeClient};
#[cfg(unix)]
use tokio::net::UnixStream;

const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;
const OP_CLOSE: u32 = 2;
const OP_PING: u32 = 3;
const OP_PONG: u32 = 4;

const IPC_TIMEOUT: Duration = Duration::from_millis(1500);
const CLIENT_ID: &str = "1532382113821753354";

#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
pub(crate) struct DiscordPrefs {
    pub enabled: bool,
    pub application_id: String,
    pub details: String,
    pub state: String,
    pub button: String,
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

#[cfg(windows)]
struct Pipe {
    stream: NamedPipeClient,
}

#[cfg(unix)]
struct Pipe {
    stream: UnixStream,
}

impl Pipe {
    #[cfg(windows)]
    async fn open(index: u8) -> Result<Self, String> {
        let path = format!(r"\\.\pipe\discord-ipc-{index}");
        let stream = ClientOptions::new()
            .open(&path)
            .map_err(|e| format!("{path}: {e}"))?;
        Ok(Self { stream })
    }

    #[cfg(unix)]
    async fn open(index: u8) -> Result<Self, String> {
        let base = std::env::var("XDG_RUNTIME_DIR")
            .or_else(|_| std::env::var("TMPDIR"))
            .or_else(|_| std::env::var("TMP"))
            .or_else(|_| std::env::var("TEMP"))
            .unwrap_or_else(|_| "/tmp".to_string());

        let candidates = [
            format!("{base}/discord-ipc-{index}"),
            format!("{base}/app/com.discordapp.Discord/discord-ipc-{index}"),
            format!("{base}/snap.discord/discord-ipc-{index}"),
            format!("{base}/.flatpak/dev.vencord.Vesktop/xdg-run/discord-ipc-{index}"),
        ];

        let mut last = String::new();
        for path in candidates {
            match UnixStream::connect(&path).await {
                Ok(stream) => {
                    return Ok(Self { stream });
                }
                Err(e) => last = format!("{path}: {e}"),
            }
        }
        Err(last)
    }

    async fn send(&mut self, opcode: u32, payload: &str) -> Result<(), String> {
        let bytes = payload.as_bytes();
        let mut frame = Vec::with_capacity(8 + bytes.len());
        frame.extend_from_slice(&opcode.to_le_bytes());
        frame.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        frame.extend_from_slice(bytes);

        self.stream
            .write_all(&frame)
            .await
            .map_err(|e| e.to_string())?;
        self.stream.flush().await.map_err(|e| e.to_string())
    }

    async fn receive(&mut self) -> Result<(u32, String), String> {
        let mut header = [0u8; 8];
        self.stream
            .read_exact(&mut header)
            .await
            .map_err(|e| e.to_string())?;

        let opcode = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
        let length = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;

        if length > 1024 * 256 {
            return Err("Discord прислал слишком большой ответ".to_string());
        }

        let mut body = vec![0u8; length];
        if length > 0 {
            self.stream
                .read_exact(&mut body)
                .await
                .map_err(|e| e.to_string())?;
        }

        Ok((opcode, String::from_utf8_lossy(&body).to_string()))
    }
}

struct Connection {
    application_id: String,
    user: Option<String>,
    pipe: Pipe,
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
    pub started_at: Option<i64>,
    pub ends_at: Option<i64>,
    pub party_id: Option<String>,
    pub party_size: Option<u32>,
    pub party_max: Option<u32>,
}

fn nonce() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("mashiro-{now}")
}

fn seconds(value: i64) -> i64 {
    if value > 100_000_000_000 {
        value / 1000
    } else {
        value
    }
}

fn clamp(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= 128 {
        return trimmed.to_string();
    }
    trimmed.chars().take(128).collect()
}

async fn handshake(application_id: &str) -> Result<Connection, String> {
    let mut last = String::new();

    for index in 0u8..10 {
        let mut pipe = match Pipe::open(index).await {
            Ok(pipe) => pipe,
            Err(e) => {
                last = e;
                continue;
            }
        };

        let hello = serde_json::json!({ "v": 1, "client_id": application_id }).to_string();
        if let Err(e) = pipe.send(OP_HANDSHAKE, &hello).await {
            last = e;
            continue;
        }

        let receive_res = tokio::time::timeout(IPC_TIMEOUT, pipe.receive()).await;
        let (opcode, body) = match receive_res {
            Ok(Ok(frame)) => frame,
            Ok(Err(e)) => {
                last = e;
                continue;
            }
            Err(_) => {
                last = format!("таймаут ответа Discord на канале {index}");
                continue;
            }
        };

        if opcode == OP_CLOSE {
            let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
            let message = parsed
                .get("message")
                .and_then(|v| v.as_str())
                .unwrap_or("Discord закрыл соединение");
            let code = parsed.get("code").and_then(|v| v.as_i64()).unwrap_or(0);

            if code == 4000 || message.to_lowercase().contains("client id") {
                return Err(format!(
                    "Discord отверг Application ID {application_id}: {message}. Создай приложение на discord.com/developers/applications и вставь его ID."
                ));
            }
            return Err(format!("Discord закрыл соединение: {message} (код {code})"));
        }

        if opcode != OP_FRAME {
            last = format!("неожиданный опкод {opcode}");
            continue;
        }

        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let event = parsed.get("evt").and_then(|v| v.as_str()).unwrap_or("");

        if event != "READY" {
            last = format!("Discord ответил событием {event}");
            continue;
        }

        let user = parsed
            .get("data")
            .and_then(|d| d.get("user"))
            .and_then(|u| u.get("username"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        return Ok(Connection {
            application_id: application_id.to_string(),
            user,
            pipe,
        });
    }

    if last.is_empty() {
        Err("Discord не найден. Запусти Discord и попробуй снова.".to_string())
    } else {
        Err(format!(
            "Discord не найден (проверено 10 каналов). Последняя ошибка: {last}"
        ))
    }
}

fn activity_json(payload: &PresencePayload, level: u8) -> serde_json::Value {
    let mut activity = serde_json::json!({
        "type": 2,
        "details": clamp(&payload.details),
        "state": clamp(&payload.state),
    });

    if level == 3 {
        return serde_json::json!({
            "details": clamp(&payload.details),
            "state": clamp(&payload.state),
        });
    }

    let map = activity.as_object_mut().expect("activity object");

    if let (Some(start), true) = (payload.started_at, level <= 2) {
        let mut timestamps = serde_json::Map::new();
        timestamps.insert("start".to_string(), seconds(start).into());
        if let Some(end) = payload.ends_at {
            timestamps.insert("end".to_string(), seconds(end).into());
        }
        map.insert(
            "timestamps".to_string(),
            serde_json::Value::Object(timestamps),
        );
    }

    if level <= 1 {
        if let Some(cover) = payload
            .cover_url
            .as_deref()
            .filter(|url| url.starts_with("https://"))
        {
            let mut assets = serde_json::Map::new();
            assets.insert("large_image".to_string(), cover.into());
            if !payload.album.trim().is_empty() {
                assets.insert("large_text".to_string(), clamp(&payload.album).into());
            }
            map.insert("assets".to_string(), serde_json::Value::Object(assets));
        }
    }

    if level == 0 {
        if let Some(size) = payload.party_size.filter(|n| *n > 0) {
            let max = payload.party_max.unwrap_or(size).max(size);
            let id = payload
                .party_id
                .clone()
                .unwrap_or_else(|| "mashiro-together".to_string());
            map.insert(
                "party".to_string(),
                serde_json::json!({ "id": id, "size": [size, max] }),
            );
        }

        let label = payload.button_label.trim();
        if !label.is_empty() && payload.track_url.starts_with("https://") {
            let short: String = label.chars().take(31).collect();
            map.insert(
                "buttons".to_string(),
                serde_json::json!([{ "label": short, "url": payload.track_url }]),
            );
        }
    }

    activity
}

async fn send_activity(
    connection: &mut Connection,
    activity: Option<serde_json::Value>,
) -> Result<(), String> {
    let args = match activity {
        Some(value) => serde_json::json!({ "pid": std::process::id(), "activity": value }),
        None => {
            serde_json::json!({ "pid": std::process::id(), "activity": serde_json::Value::Null })
        }
    };

    let nonce = nonce();
    let frame = serde_json::json!({
        "cmd": "SET_ACTIVITY",
        "nonce": nonce,
        "args": args,
    })
    .to_string();
    connection.pipe.send(OP_FRAME, &frame).await?;

    loop {
        let receive_res = tokio::time::timeout(IPC_TIMEOUT, connection.pipe.receive()).await;
        let (opcode, body) = match receive_res {
            Ok(Ok(frame)) => frame,
            Ok(Err(e)) => return Err(e),
            Err(_) => {
                return Err(
                    "Таймаут ожидания ответа Discord (клиент заблокирован или завис)".to_string(),
                )
            }
        };

        match opcode {
            OP_PING => {
                connection.pipe.send(OP_PONG, &body).await?;
                continue;
            }
            OP_PONG => continue,
            OP_CLOSE => {
                let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
                let message = parsed
                    .get("message")
                    .and_then(|v| v.as_str())
                    .unwrap_or("соединение закрыто");
                return Err(format!("Discord закрыл соединение: {message}"));
            }
            _ => {}
        }

        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        if parsed["nonce"].as_str() != Some(&nonce) {
            continue;
        }

        if parsed.get("evt").and_then(|v| v.as_str()) == Some("ERROR") {
            let message = parsed
                .get("data")
                .and_then(|d| d.get("message"))
                .and_then(|v| v.as_str())
                .unwrap_or("Discord отклонил активность");
            return Err(message.to_string());
        }

        if parsed.get("cmd").and_then(|v| v.as_str()) == Some("SET_ACTIVITY") {
            return Ok(());
        }
    }
}

async fn push(connection: &mut Connection, payload: &PresencePayload) -> Result<(), String> {
    let mut last = String::new();

    for level in 0u8..4 {
        match send_activity(connection, Some(activity_json(payload, level))).await {
            Ok(()) => {
                return Ok(());
            }
            Err(e) => {
                last = e;
            }
        }
    }

    Err(last)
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

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use tokio::net::windows::named_pipe::ServerOptions;

    #[tokio::test]
    async fn local_discord_pipe_accepts_activity_and_clear() {
        let name = format!(
            r"\\.\pipe\mashiro-test-{}-{}",
            std::process::id(),
            rand::random::<u64>()
        );
        let mut server = ServerOptions::new()
            .first_pipe_instance(true)
            .create(&name)
            .unwrap();
        let client = ClientOptions::new().open(&name).unwrap();
        let mock = tokio::spawn(async move {
            server.connect().await.unwrap();
            for expected_activity in [true, false] {
                let opcode = server.read_u32_le().await.unwrap();
                let size = server.read_u32_le().await.unwrap() as usize;
                let mut body = vec![0; size];
                server.read_exact(&mut body).await.unwrap();
                let frame: serde_json::Value = serde_json::from_slice(&body).unwrap();
                assert_eq!(opcode, OP_FRAME);
                assert_eq!(frame["cmd"], "SET_ACTIVITY");
                assert_eq!(frame["args"]["activity"].is_object(), expected_activity);
                let reply =
                    serde_json::json!({"cmd":"SET_ACTIVITY","nonce":frame["nonce"]}).to_string();
                server.write_u32_le(OP_FRAME).await.unwrap();
                server.write_u32_le(reply.len() as u32).await.unwrap();
                server.write_all(reply.as_bytes()).await.unwrap();
                server.flush().await.unwrap();
            }
        });
        let mut connection = Connection {
            application_id: CLIENT_ID.into(),
            user: None,
            pipe: Pipe { stream: client },
        };
        send_activity(
            &mut connection,
            Some(serde_json::json!({"type":2,"details":"Track"})),
        )
        .await
        .unwrap();
        send_activity(&mut connection, None).await.unwrap();
        mock.await.unwrap();
    }

    #[tokio::test]
    #[ignore = "requires a running local Discord desktop client"]
    async fn live_discord_handshake() {
        assert!(
            handshake(CLIENT_ID).await.is_ok(),
            "Discord IPC is unavailable"
        );
    }
}

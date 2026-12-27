use super::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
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
const NATIVE_BUTTON_URL: &str = "https://github.com/aeviww/yandex-music-client";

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

pub(super) struct Connection {
    pub(super) application_id: String,
    pub(super) user: Option<String>,
    pipe: Pipe,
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

pub(super) async fn handshake(application_id: &str) -> Result<Connection, String> {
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

fn activity_buttons(label: &str, track_url: &str, native_button: bool) -> Vec<serde_json::Value> {
    let mut buttons = Vec::with_capacity(2);
    let label = label.trim();
    if !label.is_empty() && track_url.starts_with("https://") {
        let short: String = label.chars().take(31).collect();
        buttons.push(serde_json::json!({"label": short, "url": track_url}));
    }
    if native_button {
        buttons.push(serde_json::json!({"label": "Mashiro Native", "url": NATIVE_BUTTON_URL}));
    }
    buttons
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

        let buttons = activity_buttons(&payload.button_label, &payload.track_url, payload.native_button);
        if !buttons.is_empty() {
            map.insert("buttons".to_owned(), serde_json::Value::Array(buttons));
        }
    }

    activity
}

pub(super) async fn send_activity(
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

pub(super) async fn push(connection: &mut Connection, payload: &PresencePayload) -> Result<(), String> {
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

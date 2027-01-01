use crate::together::account::{self, Access, Person};
use crate::together::chat::{Chat, Heard};
use crate::together::Events;
use std::collections::HashMap;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use futures_util::stream::SplitSink;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use together_crypto::encoding::{array_from_base64, from_base64, to_base64};
use together_crypto::identity;
use together_crypto::room_key::RoomSecrets;
use tokio::net::TcpStream;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time::{interval, timeout, MissedTickBehavior};
use tokio_tungstenite::tungstenite::{protocol::WebSocketConfig, Message};
use tokio_tungstenite::{connect_async_with_config, MaybeTlsStream, WebSocketStream};

use super::wire::{describe, is_fatal, ClientMessage, Peer, ServerMessage, PROTOCOL_VERSION};
use super::{crypto, keys, Outgoing, PeerInfo, RelayState, RelayStatus};

const REPLY: Duration = Duration::from_secs(10);

const PING: Duration = Duration::from_secs(15);

const EVENT_STATUS: &str = "together://relay-status";
const EVENT_MESSAGE: &str = "together://relay-message";
const EVENT_JOINED: &str = "together://relay-joined";
const EVENT_CLOSED: &str = "together://relay-closed";
const EVENT_CHAT: &str = "together://relay-chat";
const EVENT_LOG: &str = "together://log";

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;
type Writer = SplitSink<Socket, Message>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    Create,
    Join,
}

#[derive(Clone)]
pub struct Options {
    pub address: String,

    pub invite: String,
    pub nick: String,

    pub phrase: String,
    /// The mashiro account, if the person joins with it.
    pub site: Option<Access>,
    pub intent: Intent,
}

struct Room {
    secrets: RoomSecrets,
    /// The key of the site. Without the account other people stay plain nicks.
    trusted: Option<[u8; 32]>,
    chat: Option<Chat>,
}

struct Entered {
    id: u64,
    room: String,
    host: u64,
    media_token: String,
}

pub async fn run(
    app: Events,
    relay: RelayState,
    options: Options,
    orders: UnboundedReceiver<Outgoing>,
    epoch: u64,
) {
    let outcome = serve(&app, &relay, &options, orders, epoch).await;

    if !relay.owns(epoch) {
        return;
    }

    let reason = match outcome {
        Ok(()) => String::from("соединение с комнатой закрыто"),
        Err(text) => text,
    };

    relay.finish(epoch);
    note(&app, reason.clone());
    app.emit(EVENT_CLOSED, json!({ "reason": reason }));
    announce(&app, &relay.status());
}

async fn serve(
    app: &Events,
    relay: &RelayState,
    options: &Options,
    mut orders: UnboundedReceiver<Outgoing>,
    epoch: u64,
) -> Result<(), String> {
    let secrets = crypto::secrets(&options.invite)?;

    let card = match &options.site {
        Some(site) => {
            let device = keys::signing_key(&options.phrase)?.verifying_key().to_bytes();
            tokio::select! {
                result = account::prepare(site, &device) => match result {
                    Ok(card) => Some(card),
                    Err(reason) => {
                        note(app, format!("входим без аккаунта mashiro: {reason}"));
                        None
                    }
                },
                _ = orders.recv() => return Ok(()),
            }
        }
        None => None,
    };
    let trusted = card.as_ref().map(|card| card.trusted);

    note(app, format!("подключаемся к {}", options.address));
    let config = WebSocketConfig {
        max_message_size: Some(96 * 1024),
        max_frame_size: Some(96 * 1024),
        ..Default::default()
    };
    let (mut socket, _) = tokio::select! {
        result = timeout(REPLY, connect_async_with_config(options.address.clone(), Some(config), false)) => {
            result.map_err(|_| "Сервер комнаты не ответил вовремя")?
                .map_err(|error| format!("не удалось подключиться к серверу: {error}"))?
        }
        _ = orders.recv() => return Ok(()),
    };

    let entered = tokio::select! {
        result = timeout(REPLY, async {
            handshake(app, &mut socket, &options.phrase).await?;
            enter(&mut socket, options, &secrets, card.as_ref().map(|card| card.pass.as_str())).await
        }) => result.map_err(|_| "Сервер комнаты не подтвердил вход вовремя")??,
        _ = orders.recv() => return Ok(()),
    };
    if !relay.owns(epoch) {
        return Ok(());
    }

    let chat = match &card {
        Some(_) => Some(Chat::new(keys::signing_key(&options.phrase)?, secrets.ticket.clone(), entered.id)),
        None => None,
    };

    let status = RelayStatus {
        connected: true,
        address: options.address.clone(),
        room: entered.room,
        invite: options.invite.clone(),
        nick: options.nick.clone(),
        self_id: entered.id,
        host: entered.host,
        peers: Vec::new(),
        ping: 0,
        media_token: entered.media_token,
        chat_readers: chat.as_ref().map(Chat::readers),
    };

    let status = relay.update(|current| *current = status);
    announce(app, &status);
    note(app, format!("вошли в комнату, наш номер {}", entered.id));

    pump(app, relay, socket, &mut orders, &mut Room { secrets, trusted, chat }, epoch).await
}

async fn handshake(app: &Events, socket: &mut Socket, phrase: &str) -> Result<(), String> {
    let key = keys::signing_key(phrase)?;
    let public = to_base64(&key.verifying_key().to_bytes());

    send(
        socket,
        &ClientMessage::Auth {
            public,
            v: PROTOCOL_VERSION,
        },
    )
    .await?;

    let nonce = match receive(socket).await? {
        ServerMessage::Challenge { nonce } => nonce,
        ServerMessage::Error { code, text } => return Err(describe(&code, &text)),
        _ => return Err(String::from("сервер не прислал nonce")),
    };

    let raw = from_base64(&nonce).ok_or_else(|| String::from("nonce пришёл испорченным"))?;
    let signature = identity::sign_nonce(&key, &raw);

    send(
        socket,
        &ClientMessage::Proof {
            sig: to_base64(&signature.to_bytes()),
        },
    )
    .await?;

    match receive(socket).await? {
        ServerMessage::Session { ttl } => {
            note(
                app,
                format!("сервер принял подпись, сессия на {ttl} секунд"),
            );
            Ok(())
        }
        ServerMessage::Error { code, text } => Err(describe(&code, &text)),
        _ => Err(String::from("сервер не выдал сессию")),
    }
}

async fn enter(
    socket: &mut Socket,
    options: &Options,
    secrets: &RoomSecrets,
    pass: Option<&str>,
) -> Result<Entered, String> {
    // Sealed with the key of the room: the server only passes it to the other guests.
    let account = pass
        .map(|pass| crypto::seal(&secrets.key, &json!(pass)))
        .transpose()?
        .and_then(|sealed| sealed["enc"].as_str().map(str::to_owned));
    let request = match options.intent {
        Intent::Create => ClientMessage::RoomCreate {
            ticket: secrets.ticket.clone(),
            nick: options.nick.clone(),
            account,
        },
        Intent::Join => ClientMessage::RoomJoin {
            invite: secrets.ticket.clone(),
            nick: options.nick.clone(),
            account,
        },
    };

    send(socket, &request).await?;

    let mut room = String::new();
    let mut media_token = String::new();
    loop {
        match receive(socket).await? {
            ServerMessage::MediaAccess { token } => media_token = token,
            ServerMessage::Room { id, invite } => {
                if invite.is_some() {
                    return Err(String::from(
                        "сервер выдал свой код приглашения: такую комнату клиент не откроет",
                    ));
                }
                room = id;
            }
            ServerMessage::Welcome {
                id,
                room: given,
                host,
            } => {
                return Ok(Entered {
                    id,
                    room: if room.is_empty() { given } else { room },
                    host,
                    media_token,
                });
            }
            ServerMessage::Error { code, text } => return Err(describe(&code, &text)),
            _ => {}
        }
    }
}

async fn pump(
    app: &Events,
    relay: &RelayState,
    socket: Socket,
    orders: &mut UnboundedReceiver<Outgoing>,
    room: &mut Room,
    epoch: u64,
) -> Result<(), String> {
    let (mut writer, mut reader) = socket.split();

    let mut beat = interval(PING);
    beat.set_missed_tick_behavior(MissedTickBehavior::Delay);

    let mut ping_sent: Option<Instant> = None;

    loop {
        if !relay.owns(epoch) {
            let _ = writer
                .send(Message::Text(ClientMessage::RoomLeave.to_frame()))
                .await;
            let _ = writer.close().await;
            return Ok(());
        }

        tokio::select! {
            frame = reader.next() => {
                let Some(frame) = frame else {
                    return Ok(());
                };

                let frame = frame.map_err(|error| format!("связь оборвалась: {error}"))?;
                match frame {
                    Message::Text(text) => {
                        if let Ok(message) = serde_json::from_str::<ServerMessage>(&text) {
                            if matches!(message, ServerMessage::Pong) {
                                if let Some(sent) = ping_sent.take() {
                                    let ms = sent.elapsed().as_millis() as u64;
                                    let status = relay.update(|status| status.ping = ms);
                                    announce(app, &status);
                                }
                            } else {
                                let mut greeting = None;
                                if !accept(app, relay, room, message, &mut greeting) {
                                    return Ok(());
                                }
                                if let Some(value) = greeting {
                                    share(&mut writer, room, &value).await?;
                                }
                            }
                        }
                    }
                    Message::Close(_) => return Ok(()),
                    _ => {}
                }
            }
            order = orders.recv() => {
                let Some(order) = order else {
                    let _ = writer.send(Message::Text(ClientMessage::RoomLeave.to_frame())).await;
                    let _ = writer.close().await;
                    return Ok(());
                };

                match order {
                    Outgoing::Payload(value) => {
                        share(&mut writer, room, &value).await?;
                    }
                    Outgoing::Chat(text) => {
                        if let Some(value) = room.chat.as_mut().and_then(|chat| chat.write(&text)) {
                            share(&mut writer, room, &value).await?;
                        }
                    }
                    Outgoing::Handoff(to) => {
                        write(&mut writer, &ClientMessage::RoomHandoff { to }).await?;
                    }
                    Outgoing::Leave => {
                        let _ = writer.send(Message::Text(ClientMessage::RoomLeave.to_frame())).await;
                        let _ = writer.close().await;
                        return Ok(());
                    }
                }
            }
            _ = beat.tick() => {
                ping_sent = Some(Instant::now());
                write(&mut writer, &ClientMessage::Ping).await?;
            }
        }
    }
}

async fn share(writer: &mut Writer, room: &Room, value: &Value) -> Result<(), String> {
    let payload = crypto::seal(&room.secrets.key, value)?;
    write(writer, &ClientMessage::Msg { payload }).await
}

fn hear(app: &Events, relay: &RelayState, room: &mut Room, from: u64, value: &Value) -> Option<Value> {
    let chat = room.chat.as_mut()?;
    match chat.hear(from, value)? {
        Heard::Greeting => {
            let readers = chat.readers();
            let status = relay.update(|status| status.chat_readers = Some(readers));
            announce(app, &status);
            chat.greet()
        }
        Heard::Text(text) => {
            app.emit(EVENT_CHAT, json!({ "from": from, "text": text }));
            None
        }
    }
}

fn accept(
    app: &Events,
    relay: &RelayState,
    room: &mut Room,
    message: ServerMessage,
    greeting: &mut Option<Value>,
) -> bool {
    match message {
        ServerMessage::Msg {
            from,
            nick,
            payload,
        } => {
            match crypto::open(&room.secrets.key, &payload) {
                Ok(value) if matches!(value["kind"].as_str(), Some("chat" | "chat-key")) => {
                    *greeting = hear(app, relay, room, from, &value);
                }
                Ok(value) => {
                    app.emit(
                        EVENT_MESSAGE,
                        json!({ "from": from, "nick": nick, "payload": value }),
                    );
                }
                Err(reason) => note(app, format!("сообщение от {from} не открылось: {reason}")),
            }
            true
        }
        ServerMessage::Peers { peers, host } => {
            *greeting = roster(app, relay, room, peers, host);
            true
        }
        ServerMessage::Host { id } => {
            let status = relay.update(|status| status.host = id);
            announce(app, &status);
            note(app, format!("комнату ведёт участник {id}"));
            true
        }
        ServerMessage::MediaAccess { token } => {
            relay.update(|status| status.media_token = token);
            app.emit(EVENT_STATUS, ());
            true
        }
        ServerMessage::Session { ttl } => {
            note(app, format!("сессия продлена на {ttl} секунд"));
            true
        }
        ServerMessage::Error { code, text } => {
            note(app, describe(&code, &text));
            !is_fatal(&code)
        }
        _ => true,
    }
}

fn recognize(room: &Room, peer: &Peer) -> Option<Person> {
    let sealed = json!({ "enc": peer.account.as_ref()? });
    let pass = crypto::open(&room.secrets.key, &sealed).ok()?;
    account::verify(pass.as_str()?, &room.trusted?, &from_base64(&peer.key)?)
}

fn roster(app: &Events, relay: &RelayState, room: &mut Room, peers: Vec<Peer>, host: u64) -> Option<Value> {
    let before = relay.status();
    let mut members = HashMap::new();

    let fresh: Vec<PeerInfo> = peers
        .into_iter()
        .map(|peer| {
            let account = recognize(room, &peer);
            if let (Some(_), Some(device)) = (&account, array_from_base64::<32>(&peer.key)) {
                members.insert(peer.id, device);
            }
            PeerInfo {
                id: peer.id,
                nick: account.as_ref().map_or(peer.nick, |person| person.name.clone()),
                account,
            }
        })
        .collect();

    for peer in &fresh {
        let known = before.peers.iter().any(|old| old.id == peer.id);
        if !known && peer.id != before.self_id {
            app.emit(EVENT_JOINED, json!({ "id": peer.id, "nick": peer.nick }));
        }
    }

    let greeting = room.chat.as_mut().and_then(|chat| chat.set_members(members));
    let readers = room.chat.as_ref().map(Chat::readers);
    let status = relay.update(|status| {
        status.peers = fresh;
        status.host = host;
        status.chat_readers = readers;
    });

    announce(app, &status);
    greeting
}

async fn send(socket: &mut Socket, message: &ClientMessage) -> Result<(), String> {
    socket
        .send(Message::Text(message.to_frame()))
        .await
        .map_err(|error| format!("не удалось отправить сообщение: {error}"))
}

async fn write(writer: &mut Writer, message: &ClientMessage) -> Result<(), String> {
    writer
        .send(Message::Text(message.to_frame()))
        .await
        .map_err(|error| format!("не удалось отправить сообщение: {error}"))
}

async fn receive(socket: &mut Socket) -> Result<ServerMessage, String> {
    loop {
        let frame = timeout(REPLY, socket.next())
            .await
            .map_err(|_| String::from("сервер не ответил вовремя"))?
            .ok_or_else(|| String::from("сервер закрыл соединение"))?
            .map_err(|error| format!("связь оборвалась: {error}"))?;

        match frame {
            Message::Text(text) => {
                if let Ok(message) = serde_json::from_str::<ServerMessage>(&text) {
                    return Ok(message);
                }
            }
            Message::Close(_) => return Err(String::from("сервер закрыл соединение")),
            _ => {}
        }
    }
}

fn announce(app: &Events, status: &RelayStatus) {
    app.emit(EVENT_STATUS, status.clone());
}

fn note(app: &Events, text: impl Into<String>) {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_secs())
        .unwrap_or_default();

    app.emit(
        EVENT_LOG,
        json!({ "time": time, "scope": "релей", "text": text.into() }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::mpsc::unbounded_channel;

    /// Needs a relay and the site with TOGETHER_SEED on this computer:
    /// MASHIRO_LIVE_RELAY=ws://127.0.0.1:7332/ws MASHIRO_LIVE_SITE=http://127.0.0.1:3000 MASHIRO_LIVE_TOKEN=…
    #[tokio::test]
    #[ignore]
    async fn guests_recognize_accounts() {
        let var = |name: &str| std::env::var(name).unwrap();
        let origin: &'static str = Box::leak(var("MASHIRO_LIVE_SITE").into_boxed_str());
        let site = |token: String| Some(Access { name: String::new(), origin, token, avatar: true });
        let invite = crypto::fresh_invite();
        let join = |nick: &str, site, intent| {
            let options = Options {
                address: var("MASHIRO_LIVE_RELAY"),
                invite: invite.clone(),
                nick: nick.into(),
                phrase: identity::generate_phrase(12).unwrap(),
                site,
                intent,
            };
            let (sender, orders) = unbounded_channel();
            let relay = RelayState::default();
            let epoch = relay.begin(sender, RelayStatus::default());
            let (events, _) = Events::channel(eframe::egui::Context::default());
            tokio::spawn(run(events, relay.clone(), options, orders, epoch));
            relay
        };
        let host = join("ведущий", site(var("MASHIRO_LIVE_TOKEN")), Intent::Create);
        tokio::time::sleep(Duration::from_secs(2)).await;
        let plain = join("гость", None, Intent::Join);
        let expired = join("чужой", site("x".repeat(43)), Intent::Join);
        tokio::time::sleep(Duration::from_secs(2)).await;

        let seen = host.status().peers;
        assert_eq!(seen.len(), 3);
        assert!(seen[0].account.is_some());
        assert_ne!(seen[0].nick, "ведущий", "the name comes from the site");
        assert!(seen[1..].iter().all(|peer| peer.account.is_none()), "nobody else has a pass");
        // Without the account everything looks as before.
        let seen = plain.status().peers;
        assert!(seen.iter().all(|peer| peer.account.is_none()) && seen.iter().any(|peer| peer.nick == "ведущий"));
        assert!(expired.status().connected);
        for relay in [host, plain, expired] {
            relay.stop();
        }
    }

    #[tokio::test]
    #[ignore = "needs a local relay and site, like guests_recognize_accounts"]
    async fn accounts_chat_and_guests_hear_nothing() {
        let var = |name: &str| std::env::var(name).unwrap();
        let origin: &'static str = Box::leak(var("MASHIRO_LIVE_SITE").into_boxed_str());
        let site = |name: &str| Some(Access { name: String::new(), origin, token: var(name), avatar: false });
        let invite = crypto::fresh_invite();
        let join = |site, intent| {
            let options = Options {
                address: var("MASHIRO_LIVE_RELAY"),
                invite: invite.clone(),
                nick: "гость".into(),
                phrase: identity::generate_phrase(12).unwrap(),
                site,
                intent,
            };
            let (sender, orders) = unbounded_channel();
            let relay = RelayState::default();
            let epoch = relay.begin(sender, RelayStatus::default());
            let (events, received) = Events::channel(eframe::egui::Context::default());
            tokio::spawn(run(events, relay.clone(), options, orders, epoch));
            (relay, received)
        };
        let pause = || tokio::time::sleep(Duration::from_secs(2));
        let (host, mut at_host) = join(site("MASHIRO_LIVE_TOKEN"), Intent::Create);
        pause().await;
        let (friend, mut at_friend) = join(site("MASHIRO_LIVE_FRIEND_TOKEN"), Intent::Join);
        let (plain, mut at_plain) = join(None, Intent::Join);
        pause().await;
        assert_eq!(host.status().chat_readers, Some(1));
        assert_eq!(friend.status().chat_readers, Some(1));
        assert_eq!(plain.status().chat_readers, None);

        host.send(Outgoing::Chat("привет".into())).unwrap();
        friend.send(Outgoing::Chat("и тебе".into())).unwrap();
        plain.send(Outgoing::Chat("а мне".into())).unwrap();
        pause().await;
        let mut heard = [&mut at_host, &mut at_friend, &mut at_plain].map(|received| {
            let mut texts = Vec::new();
            while let Ok(event) = received.try_recv() {
                if event.kind == EVENT_CHAT {
                    texts.push(event.payload["text"].as_str().unwrap().to_owned());
                }
            }
            texts
        });
        assert_eq!(std::mem::take(&mut heard[0]), ["и тебе"]);
        assert_eq!(std::mem::take(&mut heard[1]), ["привет"]);
        assert!(heard[2].is_empty());
        friend.stop();
        pause().await;
        assert_eq!(host.status().chat_readers, Some(0));
        host.stop();
        plain.stop();
    }
}

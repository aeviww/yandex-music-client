pub(crate) mod account;
pub(crate) mod chat;
mod fallback;
pub(crate) mod invites;
mod lan;
pub(crate) mod mp3;
pub(crate) mod relay;
mod sealed;
mod sync;

use crate::App;
use eframe::egui::Context;
use lan::{commands, Mode, PeerInfo};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{HashSet, VecDeque},
    sync::mpsc,
    time::Instant,
};

#[derive(Clone)]
pub(crate) struct Events {
    tx: mpsc::SyncSender<Event>,
    ctx: Context,
}

struct Event {
    kind: &'static str,
    payload: Value,
}

impl Events {
    fn channel(ctx: Context) -> (Self, mpsc::Receiver<Event>) {
        let (tx, rx) = mpsc::sync_channel(256);
        (Self { tx, ctx }, rx)
    }

    fn emit(&self, kind: &'static str, payload: impl Serialize) {
        if kind.ends_with("status") {
            self.ctx.request_repaint();
            return;
        }
        if let Ok(payload) = serde_json::to_value(payload) {
            let _ = self.tx.try_send(Event { kind, payload });
            self.ctx.request_repaint();
        }
    }

    fn log(&self, scope: &str, text: &str) {
        self.emit(
            "together://log",
            serde_json::json!({ "scope": scope, "text": text }),
        );
    }
}

#[derive(Deserialize, Serialize)]
#[serde(default)]
pub(crate) struct TogetherPrefs {
    pub enabled: bool,
    pub show_dock: bool,
    pub relay: bool,
    /// Join relay rooms with the mashiro account when it is linked.
    pub account: bool,
    pub share_local_mp3: bool,
    pub invites: bool,
    pub invites_published: bool,
    pub chat_notices: bool,
    pub nick: String,
    pub server: String,
    pub address: String,
    pub port: u16,
}

impl Default for TogetherPrefs {
    fn default() -> Self {
        Self {
            enabled: false,
            show_dock: true,
            relay: false,
            account: true,
            share_local_mp3: false,
            invites: true,
            invites_published: false,
            chat_notices: true,
            nick: String::new(),
            server: "relay.aevi.lol".into(),
            address: String::new(),
            port: lan::DEFAULT_PORT,
        }
    }
}

enum Transport {
    Lan(lan::Lan),
    Relay(relay::RelayState),
}

#[derive(Default)]
pub(crate) struct Together {
    transport: Option<Transport>,
    events: Option<mpsc::Receiver<Event>>,
    pub error: Option<String>,
    pub connecting: bool,
    pub handoff_pending: bool,
    pub invite: String,
    pub seed_input: String,
    pub seed_reveal: Option<String>,
    pub identity: Option<String>,
    pub identity_checked: bool,
    pub identity_busy: bool,
    pub confirm_forget: bool,
    pub short_code: bool,
    pub logs: VecDeque<String>,
    pub mp3: mp3::Mp3Sync,
    pub chat: ChatLog,
    pub code_shown: bool,
    fallback: fallback::Fallback,
    epoch: u64,
    sent: Option<sync::Sent>,
    waiting: HashSet<u64>,
    ready: Option<(String, bool)>,
    lookup: Option<String>,
    lookup_failed: Option<(String, Instant)>,
}

pub(crate) const CHAT_NOTICE: &str = "Сообщение в чате комнаты";

const CHAT_HISTORY: usize = 200;

pub(crate) struct ChatLine {
    pub own: bool,
    pub name: String,
    pub avatar: Option<String>,
    pub text: String,
    pub time: String,
}

#[derive(Default)]
pub(crate) struct ChatLog {
    pub open: bool,
    pub draft: String,
    pub unread: usize,
    pub lines: VecDeque<ChatLine>,
}

impl ChatLog {
    fn add(&mut self, own: bool, person: &account::Person, text: String) {
        if self.lines.len() == CHAT_HISTORY {
            self.lines.pop_front();
        }
        self.lines.push_back(ChatLine {
            own,
            name: person.name.clone(),
            avatar: person.avatar.clone(),
            text,
            time: chrono::Local::now().format("%H:%M").to_string(),
        });
    }
}

pub(crate) struct RoomInfo {
    pub connected: bool,
    pub is_host: bool,
    pub host: u64,
    pub self_id: u64,
    pub address: String,
    pub invite: Option<String>,
    pub peers: Vec<PeerInfo>,
    pub ping: Option<u64>,
    pub lan_port: Option<u16>,
    pub chat_readers: Option<usize>,
}

pub(crate) fn on_default_server(address: &str) -> bool {
    relay::commands::clean_address(&TogetherPrefs::default().server).is_ok_and(|server| server == address)
}

impl Together {
    pub fn room(&self) -> Option<RoomInfo> {
        match self.transport.as_ref()? {
            Transport::Lan(lan) => {
                let info = commands::together_status(lan.clone());
                Some(RoomInfo {
                    connected: info.mode == Mode::Host
                        || (info.mode == Mode::Guest && info.self_id != 0),
                    is_host: info.mode == Mode::Host,
                    host: lan::HOST_ID,
                    self_id: info.self_id,
                    address: info
                        .address
                        .map(|ip| {
                            if ip.contains(':') {
                                format!("[{ip}]:{}", info.port)
                            } else {
                                format!("{ip}:{}", info.port)
                            }
                        })
                        .unwrap_or_else(|| format!("127.0.0.1:{}", info.port)),
                    invite: None,
                    peers: info.peers,
                    ping: None,
                    lan_port: Some(info.port),
                    chat_readers: None,
                })
            }
            Transport::Relay(relay) => {
                let info = relay.status();
                Some(RoomInfo {
                    connected: info.connected,
                    is_host: info.is_host(),
                    host: info.host,
                    self_id: info.self_id,
                    address: info.address,
                    invite: Some(info.invite),
                    peers: info
                        .peers
                        .into_iter()
                        .map(|p| PeerInfo {
                            id: p.id,
                            nick: p.nick,
                            account: p.account,
                        })
                        .collect(),
                    ping: Some(info.ping),
                    lan_port: None,
                    chat_readers: info.chat_readers,
                })
            }
        }
    }

    pub fn active(&self) -> bool {
        self.transport.is_some()
    }

    pub fn guest(&self) -> bool {
        self.room()
            .is_some_and(|room| room.connected && !room.is_host)
    }

    pub fn discord_party(&self) -> Option<(String, u32)> {
        let room = self.room().filter(|room| room.connected)?;
        // The Discord activity never contains the room's invitation or its private address.
        Some((
            format!("mashiro-{}", std::process::id()),
            room.peers.len().max(1) as u32,
        ))
    }

    pub fn waiting(&self, id: u64) -> bool {
        self.waiting.contains(&id)
    }

    fn send(&self, value: Value) -> Result<(), String> {
        match self.transport.as_ref() {
            Some(Transport::Lan(lan)) => commands::together_send(lan.clone(), value),
            Some(Transport::Relay(relay)) => relay::commands::together_relay_send(relay, value),
            None => Err("Нет соединения с комнатой".into()),
        }
    }

    pub fn stop(&mut self) {
        match self.transport.take() {
            Some(Transport::Lan(lan)) => lan.stop(),
            Some(Transport::Relay(relay)) => relay.stop(),
            None => {}
        }
        self.events = None;
        self.connecting = false;
        self.handoff_pending = false;
        self.sent = None;
        self.waiting.clear();
        self.ready = None;
        self.lookup = None;
        self.lookup_failed = None;
        self.mp3 = Default::default();
        self.chat = Default::default();
        self.code_shown = false;
        self.fallback = Default::default();
        self.epoch += 1;
    }
}

impl Drop for Together {
    fn drop(&mut self) {
        self.stop();
    }
}

impl App {
    /// The name a room sees by default. A hidden account name stays hidden there too.
    pub(crate) fn room_nick(&self) -> String {
        if self.prefs.hide_account && self.prefs.custom_name.trim().is_empty() {
            String::new()
        } else {
            self.account_display_name().to_owned()
        }
    }

    fn room_account(&self) -> Option<account::Access> {
        Some(account::Access {
            name: self.site_person()?.name.clone(),
            origin: crate::web_login::site_origin(),
            token: self.site_token()?,
            avatar: !self.prefs.hide_avatar,
        })
    }

    pub(crate) fn leave_together(&mut self) {
        let guest = self.together.guest();
        let shared_mp3 = self.current().is_some_and(|track| {
            mp3::is_room_mp3(&track.id)
                || fallback::is_local_alias(&track.id)
                || self.fallback_audio(&track.id).is_some()
        });
        self.together.stop();
        if shared_mp3 {
            self.player.sink = None;
            self.set_room_queue(Vec::new(), 0);
        }
        if (guest && self.player.loading) || shared_mp3 {
            self.player.serial += 1;
            self.player.loading = false;
        }
    }

    pub(crate) fn start_together(&mut self, host: bool) {
        self.connect_room(host, self.prefs.together.server.clone());
    }

    fn connect_room(&mut self, host: bool, server: String) {
        if !self.prefs.together.enabled || self.together.active() {
            return;
        }
        self.together.error = None;
        self.together.identity_checked = false;
        self.together.logs.clear();
        self.save_prefs();
        let (events, rx) = Events::channel(self.ctx.clone());
        let p = &self.prefs.together;
        let site = if p.relay && p.account { self.room_account() } else { None };
        let nick = match (&site, p.nick.trim()) {
            (Some(site), _) => site.name.clone(),
            (None, "") => self.room_nick(),
            (None, nick) => nick.to_owned(),
        };
        let (address, port) = (p.address.clone(), p.port);
        self.together.events = Some(rx);
        if p.relay {
            let relay = relay::RelayState::default();
            let result = if host {
                let invite = self.together.short_code.then(relay::crypto::short_invite);
                relay::commands::together_relay_create(
                    events,
                    &relay,
                    server,
                    nick,
                    invite,
                    site,
                )
            } else {
                relay::commands::together_relay_join(
                    events,
                    &relay,
                    server,
                    nick,
                    self.together.invite.clone(),
                    site,
                )
            };
            match result {
                Ok(_) => {
                    self.together.transport = Some(Transport::Relay(relay));
                    self.together.connecting = true;
                }
                Err(error) => self.together.error = Some(error),
            }
        } else {
            let lan = lan::Lan::new(events);
            self.together.transport = Some(Transport::Lan(lan.clone()));
            self.together.connecting = true;
            self.connect_lan(lan, host, nick, address, port);
        }
    }

    fn connect_lan(&mut self, lan: lan::Lan, host: bool, nick: String, address: String, port: u16) {
        let epoch = self.together.epoch;
        self.task(
            async move {
                tokio::task::spawn_blocking(move || {
                    if host {
                        commands::together_host(lan, nick, Some(port))
                    } else {
                        commands::together_join(lan, address, nick)
                    }
                })
                .await
                .map_err(|e| e.to_string())?
            },
            move |app, result| {
                if app.together.epoch != epoch {
                    return;
                }
                app.together.connecting = false;
                if let Err(error) = result {
                    app.leave_together();
                    app.together.error = Some(error);
                }
            },
        );
    }

    pub(crate) fn send_chat(&mut self) {
        let text = chat::clean(&self.together.chat.draft);
        let Some(room) = self.together.room().filter(|room| room.connected && room.chat_readers.is_some_and(|n| n > 0)) else {
            return;
        };
        let person = room
            .peers
            .into_iter()
            .find(|peer| peer.id == room.self_id)
            .and_then(|peer| peer.account);
        let (Some(person), Some(Transport::Relay(relay)), false) = (person, &self.together.transport, text.is_empty()) else {
            return;
        };
        match relay.send(relay::Outgoing::Chat(text.clone())) {
            Ok(()) => {
                self.together.chat.draft.clear();
                self.together.chat.add(true, &person, text);
            }
            Err(error) => self.together.error = Some(error),
        }
    }

    fn receive_chat(&mut self, from: u64, text: &str) {
        let Some(person) = self
            .together
            .room()
            .and_then(|room| room.peers.into_iter().find(|peer| peer.id == from))
            .and_then(|peer| peer.account)
        else {
            return;
        };
        self.together.chat.add(false, &person, text.to_owned());
        if self.together.chat.open {
            return;
        }
        self.together.chat.unread += 1;
        if self.prefs.together.chat_notices {
            self.notify_with(
                crate::Tone::Info,
                CHAT_NOTICE,
                format!("{}: {text}", person.name),
                Some(("Открыть", Box::new(|app| app.together.chat.open = true))),
            );
        }
    }

    pub(crate) fn handoff_together(&mut self, to: u64) {
        let Some(room) = self
            .together
            .room()
            .filter(|room| room.is_host && to != room.self_id)
        else {
            return;
        };
        if self.together.handoff_pending {
            return;
        }
        let result = match self.together.transport.as_ref() {
            Some(Transport::Relay(relay)) => relay::commands::together_relay_handoff(relay, to),
            Some(Transport::Lan(lan)) => {
                let Some(address) = commands::together_peer_address(lan.clone(), to) else {
                    return;
                };
                let Some(peer) = room.peers.iter().find(|peer| peer.id == to) else {
                    return;
                };
                let port = room.lan_port.unwrap_or(lan::DEFAULT_PORT);
                let result = self.together.send(serde_json::json!({
                    "kind": "handoff", "to": to, "nick": peer.nick, "address": address, "port": port,
                }));
                if result.is_ok() {
                    self.together.handoff_pending = true;
                    let epoch = self.together.epoch;
                    self.task(
                        async {
                            tokio::time::sleep(std::time::Duration::from_millis(450)).await;
                            Ok(())
                        },
                        move |app, _| {
                            if app.together.epoch == epoch {
                                app.follow_handoff(false, address, port);
                            }
                        },
                    );
                }
                result
            }
            None => return,
        };
        if let Err(error) = result {
            self.together.error = Some(error);
        }
    }

    fn follow_handoff(&mut self, host: bool, address: String, port: u16) {
        let nick = self
            .together
            .room()
            .and_then(|room| {
                room.peers
                    .into_iter()
                    .find(|p| p.id == room.self_id)
                    .map(|p| p.nick)
            })
            .unwrap_or_else(|| self.prefs.together.nick.clone());
        let target = if address.contains(':') {
            format!("[{address}]:{port}")
        } else {
            format!("{address}:{port}")
        };
        self.together.stop();
        let (events, rx) = Events::channel(self.ctx.clone());
        let lan = lan::Lan::new(events);
        self.together.transport = Some(Transport::Lan(lan.clone()));
        self.together.events = Some(rx);
        self.together.connecting = true;
        if host {
            self.connect_lan(lan, true, nick, target, port);
        } else {
            let epoch = self.together.epoch;
            self.task(
                async move {
                    let mut last = String::new();
                    for _ in 0..6 {
                        tokio::time::sleep(std::time::Duration::from_millis(700)).await;
                        let (lan, target, nick) = (lan.clone(), target.clone(), nick.clone());
                        match tokio::task::spawn_blocking(move || {
                            commands::together_join(lan, target, nick)
                        })
                        .await
                        {
                            Ok(Ok(_)) => return Ok(()),
                            Ok(Err(error)) => last = error,
                            Err(error) => return Err(error.to_string()),
                        }
                    }
                    Err(last)
                },
                move |app, result| {
                    if app.together.epoch != epoch {
                        return;
                    }
                    app.together.connecting = false;
                    if let Err(error) = result {
                        app.leave_together();
                        app.together.error = Some(error);
                    }
                },
            );
        }
    }
}

pub(crate) fn is_room_file(id: &str) -> bool {
    mp3::is_room_mp3(id) || fallback::is_local_alias(id)
}

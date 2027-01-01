use super::{relay::commands::clean_address, sealed};
use crate::{App, Tone};
use chrono::{DateTime, Local};
use eframe::egui::{Context, UserAttentionType, ViewportCommand};
use reqwest::{header::HeaderValue, Method};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};
use x25519_dalek::{PublicKey, StaticSecret};

const POLL: Duration = Duration::from_secs(15);
const RETRY: Duration = Duration::from_secs(60);
const LIFETIME: Duration = Duration::from_secs(600);
const FRIENDS: Duration = Duration::from_secs(30);
const REPEAT: Duration = Duration::from_secs(30);

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Friend {
    pub handle: String,
    pub name: String,
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub online: bool,
    #[serde(default)]
    keys: Vec<String>,
}

impl Friend {
    pub fn reachable(&self) -> bool {
        !self.keys.is_empty()
    }
}

#[derive(Clone, Deserialize)]
pub(crate) struct Muted {
    pub handle: String,
    pub name: String,
    until: Option<String>,
}

impl Muted {
    pub fn until(&self) -> Option<String> {
        self.until.as_deref().and_then(moment)
    }
}

#[derive(Deserialize)]
struct Letter {
    id: String,
    sealed: String,
    sender: Friend,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Inbox {
    key: Option<String>,
    paused_until: Option<String>,
    muted: Vec<Muted>,
    invites: Vec<Letter>,
}

#[derive(Serialize, Deserialize)]
struct Ticket {
    server: String,
    invite: String,
}

#[derive(Clone)]
pub(crate) struct Incoming {
    pub id: String,
    pub sender: Friend,
    pub server: String,
    invite: String,
    received: Instant,
}

impl Incoming {
    pub fn host(&self) -> String {
        url::Url::parse(&self.server)
            .ok()
            .and_then(|url| url.host_str().map(str::to_owned))
            .unwrap_or_default()
    }
}

#[derive(Default)]
pub(crate) struct Invites {
    account: String,
    secret: Option<StaticSecret>,
    busy: bool,
    next: Option<Instant>,
    pub friends: Option<Vec<Friend>>,
    friends_next: Option<Instant>,
    sent: HashMap<String, Instant>,
    pub incoming: Vec<Incoming>,
    seen: HashSet<String>,
    paused_until: Option<String>,
    pub muted: Vec<Muted>,
}

impl Invites {
    pub fn sent(&self, handle: &str) -> bool {
        self.sent.get(handle).is_some_and(|at| at.elapsed() < REPEAT)
    }

    pub fn paused_until(&self) -> Option<String> {
        self.paused_until.as_deref().and_then(moment)
    }
}

#[derive(Clone)]
struct Site {
    origin: &'static str,
    token: String,
}

#[derive(Debug, PartialEq)]
enum Failure {
    Missing,
    Busy,
    Offline,
}

impl Failure {
    fn text(&self) -> &'static str {
        match self {
            Self::Missing => "Этого человека больше нет в друзьях.",
            Self::Busy => "Слишком часто. Попробуй через минуту.",
            Self::Offline => "Сайт не ответил. Попробуй ещё раз.",
        }
    }
}

impl Site {
    async fn ask(&self, method: Method, path: &str, body: Option<Value>) -> Result<Value, Failure> {
        let mut builder = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(10));
        if self.origin != crate::web_login::ORIGIN {
            builder = builder.no_proxy();
        }
        let mut bearer = HeaderValue::from_str(&format!("Bearer {}", self.token)).map_err(|_| Failure::Offline)?;
        bearer.set_sensitive(true);
        let mut request = builder
            .build()
            .map_err(|_| Failure::Offline)?
            .request(method, format!("{}/auth/app/{path}", self.origin))
            .header("Authorization", bearer);
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await.map_err(|_| Failure::Offline)?;
        match response.status().as_u16() {
            200 => response.json().await.map_err(|_| Failure::Offline),
            204 => Ok(Value::Null),
            404 => Err(Failure::Missing),
            429 => Err(Failure::Busy),
            _ => Err(Failure::Offline),
        }
    }

    async fn inbox(&self, key: &str) -> Result<Inbox, Failure> {
        let value = self.ask(Method::GET, "invites", None).await?;
        let inbox: Inbox = serde_json::from_value(value).map_err(|_| Failure::Offline)?;
        if inbox.key.as_deref() != Some(key) {
            self.ask(Method::POST, "invites/key", Some(json!({ "key": key }))).await?;
        }
        Ok(inbox)
    }
}

fn moment(text: &str) -> Option<String> {
    let at = DateTime::parse_from_rfc3339(text).ok()?.with_timezone(&Local);
    let now = Local::now();
    (at > now).then(|| {
        let format = if at.date_naive() == now.date_naive() { "%H:%M" } else { "%d.%m, %H:%M" };
        at.format(format).to_string()
    })
}

fn stored(account: &str) -> Result<keyring::Entry, keyring::Error> {
    keyring::Entry::new("mashiro.music", &format!("invites-{account}"))
}

fn load_secret(account: &str) -> Option<StaticSecret> {
    let entry = stored(account).ok()?;
    let saved = entry
        .get_password()
        .ok()
        .and_then(|text| hex::decode(text).ok())
        .and_then(|bytes| <[u8; 32]>::try_from(bytes).ok());
    if let Some(bytes) = saved {
        return Some(StaticSecret::from(bytes));
    }
    let secret = sealed::fresh_secret();
    entry.set_password(&hex::encode(secret.as_bytes())).ok()?;
    Some(secret)
}

fn unseal(secret: &StaticSecret, sealed: &str, own_server: Option<&str>) -> Option<Ticket> {
    let ticket: Ticket = serde_json::from_slice(&sealed::open_with(secret, sealed)?).ok()?;
    let server = clean_address(&ticket.server).ok()?;
    let trusted = server.starts_with("wss://") || own_server == Some(server.as_str());
    (trusted && server == ticket.server && together_crypto::invite::looks_valid(&ticket.invite)).then_some(ticket)
}

impl App {
    fn invite_site(&self) -> Option<Site> {
        Some(Site { origin: crate::web_login::site_origin(), token: self.site_token()? })
    }

    fn ask_invites(
        &self,
        method: Method,
        path: String,
        body: Option<Value>,
        done: impl FnOnce(&mut App, Result<Value, Failure>) + Send + 'static,
    ) {
        let Some(site) = self.invite_site() else { return };
        let account = self.invites.account.clone();
        self.task(
            async move { Ok(site.ask(method, &path, body).await) },
            move |app, result| {
                if let Ok(result) = result {
                    if app.invites.account == account {
                        done(app, result);
                    }
                }
            },
        );
    }

    pub(crate) fn tick_invites(&mut self, ctx: &Context) {
        let Some(account) = self.site_person().and_then(|_| self.social_account()) else {
            if !self.invites.account.is_empty() {
                self.invites = Default::default();
            }
            return;
        };
        if self.invites.account != account {
            self.invites = Invites { account: account.clone(), ..Default::default() };
        }
        self.invites.incoming.retain(|invite| invite.received.elapsed() < LIFETIME);
        let enabled = self.prefs.together.invites;
        if !enabled && !self.prefs.together.invites_published {
            return;
        }
        ctx.request_repaint_after(POLL);
        let now = Instant::now();
        if self.invites.busy || self.invites.next.is_some_and(|at| now < at) {
            return;
        }
        self.invites.next = Some(now + RETRY);
        if !enabled {
            self.withdraw_invites(account);
            return;
        }
        if self.invites.secret.is_none() {
            self.invites.secret = load_secret(&account);
        }
        let Some(secret) = &self.invites.secret else { return };
        let key = hex::encode(PublicKey::from(secret).as_bytes());
        let Some(site) = self.invite_site() else { return };
        if !self.prefs.together.invites_published {
            self.prefs.together.invites_published = true;
            self.save_prefs();
        }
        self.invites.busy = true;
        self.task(async move { Ok(site.inbox(&key).await) }, move |app, result| {
            if app.invites.account != account {
                return;
            }
            app.invites.busy = false;
            if let Ok(Ok(inbox)) = result {
                app.invites.next = Some(Instant::now() + POLL);
                if app.prefs.together.invites {
                    app.receive_invites(inbox);
                }
            }
        });
    }

    fn withdraw_invites(&mut self, account: String) {
        if self.site_token().is_none() {
            return;
        }
        self.invites.busy = true;
        self.ask_invites(Method::DELETE, "invites/key".into(), None, move |app, result| {
            app.invites.busy = false;
            if result.is_ok() && !app.prefs.together.invites {
                let _ = stored(&account).and_then(|entry| entry.delete_credential());
                app.invites.secret = None;
                app.prefs.together.invites_published = false;
                app.save_prefs();
            }
        });
    }

    fn receive_invites(&mut self, inbox: Inbox) {
        self.invites.paused_until = inbox.paused_until;
        self.invites.muted = inbox.muted;
        let ids: HashSet<_> = inbox.invites.iter().map(|letter| letter.id.clone()).collect();
        self.invites.incoming.retain(|invite| ids.contains(&invite.id));
        let own_server = clean_address(&self.prefs.together.server).ok();
        let mut arrived = false;
        for letter in inbox.invites {
            if self.invites.seen.contains(&letter.id) {
                continue;
            }
            let ticket = self
                .invites
                .secret
                .as_ref()
                .and_then(|secret| unseal(secret, &letter.sealed, own_server.as_deref()));
            if let Some(Ticket { server, invite }) = ticket {
                self.invites.incoming.push(Incoming {
                    id: letter.id,
                    sender: letter.sender,
                    server,
                    invite,
                    received: Instant::now(),
                });
                arrived = true;
            }
        }
        self.invites.seen = ids;
        if arrived && !self.ctx.input(|i| i.focused) {
            self.ctx
                .send_viewport_cmd(ViewportCommand::RequestUserAttention(UserAttentionType::Informational));
        }
    }

    pub(crate) fn set_invites_enabled(&mut self, enabled: bool) {
        self.prefs.together.invites = enabled;
        self.invites.next = None;
        self.invites.incoming.clear();
        self.save_prefs();
        self.ctx.request_repaint();
    }

    pub(crate) fn refresh_friends(&mut self) {
        let now = Instant::now();
        if self.invites.friends_next.is_some_and(|at| now < at) {
            return;
        }
        self.invites.friends_next = Some(now + FRIENDS);
        self.ctx.request_repaint_after(FRIENDS);
        self.ask_invites(Method::GET, "friends".into(), None, |app, result| {
            if let Some(friends) = result
                .ok()
                .and_then(|mut value| serde_json::from_value(value["friends"].take()).ok())
            {
                app.invites.friends = Some(friends);
            }
        });
    }

    pub(crate) fn send_room_invite(&mut self, friend: &Friend) {
        let Some(room) = self.together.room().filter(|room| room.connected && room.is_host) else { return };
        let Some(invite) = room.invite else { return };
        let Ok(plain) = serde_json::to_vec(&Ticket { server: room.address, invite }) else { return };
        let boxes: Vec<_> = friend
            .keys
            .iter()
            .filter_map(|key| {
                let device = hex::decode(key).ok()?.try_into().ok()?;
                Some(json!({ "key": key, "sealed": sealed::seal_for(&device, &plain)? }))
            })
            .collect();
        if boxes.is_empty() {
            return;
        }
        let handle = friend.handle.clone();
        self.invites.sent.insert(handle.clone(), Instant::now());
        self.ctx.request_repaint_after(REPEAT);
        let body = json!({ "handle": handle, "boxes": boxes });
        self.ask_invites(Method::POST, "invites".into(), Some(body), move |app, result| {
            if let Err(failure) = result {
                app.invites.sent.remove(&handle);
                app.notify(Tone::Bad, "Приглашение не отправилось", failure.text());
            }
        });
    }

    fn take_invite(&mut self, id: &str) -> Option<Incoming> {
        let index = self.invites.incoming.iter().position(|invite| invite.id == id)?;
        let invite = self.invites.incoming.remove(index);
        self.ask_invites(Method::DELETE, format!("invites/{id}"), None, |_, _| {});
        Some(invite)
    }

    pub(crate) fn dismiss_invite(&mut self, id: &str) {
        self.take_invite(id);
    }

    pub(crate) fn accept_invite(&mut self, id: &str) {
        let Some(invite) = self.take_invite(id) else { return };
        if self.together.active() {
            self.leave_together();
        }
        self.prefs.together.enabled = true;
        self.prefs.together.relay = true;
        self.together.invite = invite.invite;
        self.connect_room(false, invite.server);
    }

    fn change_quiet(&mut self, method: Method, path: String, body: Option<Value>) {
        self.ask_invites(method, path, body, |app, result| match result {
            Ok(_) => app.invites.next = None,
            Err(failure) => app.notify(Tone::Bad, "Не удалось изменить уведомления", failure.text()),
        });
    }

    pub(crate) fn mute_friend(&mut self, handle: &str, minutes: Option<u32>) {
        self.invites.incoming.retain(|invite| invite.sender.handle != handle);
        self.change_quiet(Method::POST, format!("invites/mutes/{handle}"), Some(json!({ "minutes": minutes })));
    }

    pub(crate) fn unmute_friend(&mut self, handle: &str) {
        self.invites.muted.retain(|muted| muted.handle != handle);
        self.change_quiet(Method::DELETE, format!("invites/mutes/{handle}"), None);
    }

    pub(crate) fn pause_invites(&mut self, minutes: u32) {
        if minutes > 0 {
            self.invites.incoming.clear();
        } else {
            self.invites.paused_until = None;
        }
        self.change_quiet(Method::POST, "invites/pause".into(), Some(json!({ "minutes": minutes })));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seal(secret: &StaticSecret, server: &str, invite: &str) -> String {
        let plain = serde_json::to_vec(&Ticket { server: server.into(), invite: invite.into() }).unwrap();
        sealed::seal_for(PublicKey::from(secret).as_bytes(), &plain).unwrap()
    }

    #[test]
    fn invitations_lead_only_to_safe_addresses() {
        let secret = sealed::fresh_secret();
        let code = together_crypto::invite::words();
        let open = |server: &str, own| unseal(&secret, &seal(&secret, server, &code), own);
        let ticket = open("wss://relay.aevi.lol/ws", None).unwrap();
        assert_eq!((ticket.server.as_str(), ticket.invite.as_str()), ("wss://relay.aevi.lol/ws", code.as_str()));
        assert!(open("ws://127.0.0.1:7332/ws", None).is_none());
        assert!(open("ws://127.0.0.1:7332/ws", Some("ws://127.0.0.1:7332/ws")).is_some());
        for server in ["ws://example.com/ws", "wss://user:pass@example.com/ws", "", "file:///c:/"] {
            assert!(open(server, None).is_none(), "{server}");
        }
        assert!(unseal(&secret, &seal(&secret, "wss://relay.aevi.lol/ws", "?"), None).is_none());
        assert!(unseal(&sealed::fresh_secret(), &seal(&secret, "wss://relay.aevi.lol/ws", &code), None).is_none());
    }

    #[test]
    fn only_a_future_pause_is_shown() {
        assert!(moment("2020-01-01T00:00:00.000Z").is_none());
        assert!(moment("3020-01-01T00:00:00.000Z").is_some());
        assert!(moment("soon").is_none());
    }

    #[tokio::test]
    #[ignore = "needs a local site with two friends, see relay/client.rs"]
    async fn a_friend_receives_a_sealed_invitation() {
        let var = |name: &str| std::env::var(name).unwrap();
        let origin: &'static str = Box::leak(var("MASHIRO_LIVE_SITE").into_boxed_str());
        let host = Site { origin, token: var("MASHIRO_LIVE_TOKEN") };
        let friend = Site { origin, token: var("MASHIRO_LIVE_FRIEND_TOKEN") };
        let secret = sealed::fresh_secret();
        let key = hex::encode(PublicKey::from(&secret).as_bytes());
        friend.inbox(&key).await.unwrap();

        let mut listed = host.ask(Method::GET, "friends", None).await.unwrap();
        let friends: Vec<Friend> = serde_json::from_value(listed["friends"].take()).unwrap();
        let target = friends.iter().find(|friend| friend.keys.contains(&key)).unwrap();
        assert!(target.reachable());
        let sealed = seal(&secret, "wss://relay.aevi.lol/ws", "olive canyon");
        let body = json!({ "handle": target.handle, "boxes": [{ "key": key, "sealed": sealed }] });
        host.ask(Method::POST, "invites", Some(body)).await.unwrap();

        let inbox = friend.inbox(&key).await.unwrap();
        let letter = &inbox.invites[0];
        assert_eq!(unseal(&secret, &letter.sealed, None).unwrap().invite, "olive canyon");
        friend.ask(Method::DELETE, &format!("invites/{}", letter.id), None).await.unwrap();
        let mutes = format!("invites/mutes/{}", letter.sender.handle);
        friend.ask(Method::POST, &mutes, Some(json!({ "minutes": 60 }))).await.unwrap();
        friend.ask(Method::POST, "invites/pause", Some(json!({ "minutes": 60 }))).await.unwrap();
        let inbox = friend.inbox(&key).await.unwrap();
        assert!(inbox.invites.is_empty() && inbox.muted[0].until().is_some());
        assert!(inbox.paused_until.as_deref().and_then(moment).is_some());
        friend.ask(Method::DELETE, &mutes, None).await.unwrap();
        friend.ask(Method::POST, "invites/pause", Some(json!({ "minutes": 0 }))).await.unwrap();
        friend.ask(Method::DELETE, "invites/key", None).await.unwrap();
    }
}

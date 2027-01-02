//! The profile on the mashiro site. Nothing is sent until the person allows a kind of data
//! by name, for this Yandex account on this computer. The site decides who sees it.
use crate::{music::artist, web_login::{site_bearer, site_origin}, App, Update};
use eframe::egui::Context;
use reqwest::header::HeaderValue;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};

const HEARTBEAT: Duration = Duration::from_secs(60);
const QUIET: Duration = Duration::from_secs(600);
const LINK_WINDOW: Duration = Duration::from_secs(600);
/// A track counts as listened after this many seconds.
const COUNTED: f64 = 30.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    Online,
    Listening,
    History,
    Stats,
}
impl Kind {
    pub(crate) const ALL: [Self; 4] = [Self::Online, Self::Listening, Self::History, Self::Stats];

    pub(crate) fn key(self) -> &'static str {
        ["online", "listening", "history", "stats"][self as usize]
    }
    pub(crate) fn title(self) -> &'static str {
        [
            "Когда я в сети",
            "Что играет сейчас",
            "Последние треки",
            "Статистика прослушиваний",
        ][self as usize]
    }
    pub(crate) fn description(self) -> &'static str {
        [
            "Время, когда mashiro открыт на этом компьютере.",
            "Название, исполнитель и обложка текущего трека, пока он играет.",
            "Треки, которые звучали дольше 30 секунд, и время. Хранятся 90 дней.",
            "Сколько минут в день и каких исполнителей ты слушаешь. Без списка треков.",
        ][self as usize]
    }
}

/// What the person allowed. A new kind of data must be a new field that starts as `false`.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Consent {
    pub(crate) answered: bool,
    pub(crate) online: bool,
    pub(crate) listening: bool,
    pub(crate) history: bool,
    pub(crate) stats: bool,
    /// The app and the site are one account: the name and picture from the site, a pass for rooms.
    pub(crate) account: bool,
    /// Kinds turned on at the site and refused here. Not asked again until turned on anew.
    pub(crate) refused: Vec<String>,
}
impl Consent {
    pub(crate) fn get(&self, kind: Kind) -> bool {
        [self.online, self.listening, self.history, self.stats][kind as usize]
    }
    pub(crate) fn set(&mut self, kind: Kind, on: bool) {
        *match kind {
            Kind::Online => &mut self.online,
            Kind::Listening => &mut self.listening,
            Kind::History => &mut self.history,
            Kind::Stats => &mut self.stats,
        } = on;
        if on {
            self.refused.retain(|key| key != kind.key());
        }
    }
    pub(crate) fn any(&self) -> bool {
        Kind::ALL.iter().any(|&kind| self.get(kind))
    }
    pub(crate) fn connected(&self) -> bool {
        self.account || self.any()
    }
    fn refuse(&mut self, kind: Kind) {
        if !self.refused.iter().any(|key| key == kind.key()) {
            self.refused.push(kind.key().into());
        }
    }
    /// Kinds the site has turned on that this computer was never allowed to send.
    fn requested(&mut self, site: &Collected) -> Vec<Kind> {
        self.refused
            .retain(|key| site.get(key).and_then(Value::as_bool) == Some(true));
        Kind::ALL
            .into_iter()
            .filter(|kind| {
                site.get(kind.key()).and_then(Value::as_bool) == Some(true)
                    && !self.get(*kind)
                    && !self.refused.iter().any(|key| key == kind.key())
            })
            .collect()
    }
}

type Collected = Map<String, Value>;

/// The owner of the profile, as the site shows them to themselves.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct Person {
    pub(crate) handle: String,
    pub(crate) name: String,
    pub(crate) avatar_url: Option<String>,
}

#[derive(Clone, PartialEq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Track {
    id: String,
    title: String,
    artist: String,
    album_id: Option<String>,
    cover: Option<String>,
}
impl Track {
    /// Local files, room files and generated music never leave the computer.
    fn new(track: &crate::TrackDto) -> Option<Self> {
        let id = track.id.split(':').next()?;
        let by = artist(track);
        if track.id.split(':').any(|part| part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()))
            || track.title.trim().is_empty()
            || by.trim().is_empty()
        {
            return None;
        }
        Some(Self {
            id: id.into(),
            title: track.title.clone(),
            artist: by,
            album_id: track.album_id.clone().filter(|id| id.bytes().all(|b| b.is_ascii_digit())),
            cover: track.cover_url.as_deref().map(|url| {
                match url.strip_prefix("//") {
                    Some(rest) => format!("https://{rest}"),
                    None => url.replacen("http://", "https://", 1),
                }
            }),
        })
    }
}

#[derive(Clone, PartialEq, Debug, Serialize)]
struct Listened {
    track: Track,
    seconds: u32,
    counted: bool,
}

/// Turns ticks of playback into whole seconds per track.
#[derive(Default)]
struct Meter {
    now: Option<(u64, Track)>,
    total: f64,
    unsent: f64,
    counted: bool,
    counted_unsent: bool,
    ready: Vec<Listened>,
}
impl Meter {
    fn hear(&mut self, serial: u64, track: Track, seconds: f64) {
        if self.now.as_ref().map(|(serial, _)| *serial) != Some(serial) {
            self.flush();
            *self = Self {
                now: Some((serial, track)),
                ready: std::mem::take(&mut self.ready),
                ..Default::default()
            };
        }
        self.total += seconds;
        self.unsent += seconds;
        if !self.counted && self.total >= COUNTED {
            self.counted = true;
            self.counted_unsent = true;
        }
    }
    fn flush(&mut self) {
        let Some((_, track)) = &self.now else { return };
        let seconds = self.unsent.floor();
        if seconds < 1. && !self.counted_unsent {
            return;
        }
        self.unsent -= seconds;
        self.ready.push(Listened {
            track: track.clone(),
            seconds: seconds.min(3600.) as u32,
            counted: std::mem::take(&mut self.counted_unsent),
        });
        let extra = self.ready.len().saturating_sub(50);
        self.ready.drain(..extra);
    }
    fn take(&mut self) -> Vec<Listened> {
        self.flush();
        std::mem::take(&mut self.ready)
    }
    fn put_back(&mut self, mut list: Vec<Listened>) {
        list.append(&mut self.ready);
        let extra = list.len().saturating_sub(50);
        list.drain(..extra);
        self.ready = list;
    }
}

#[derive(Default)]
pub(crate) struct Social {
    account: String,
    token: Option<String>,
    login_token: Option<String>,
    token_read: bool,
    link_until: Option<Instant>,
    busy: bool,
    pub(crate) linking: bool,
    pub(crate) offer_link: bool,
    retry: Option<Instant>,
    sent: Option<Instant>,
    sent_track: Option<String>,
    clock: Option<Instant>,
    meter: Meter,
    changes: Map<String, Value>,
    /// The last permission was taken back: tell the site to forget this computer.
    leaving: bool,
    refreshed: Option<Instant>,
    /// Kinds the site asks for. The dialog shows them one at a time.
    pub(crate) asked: Vec<Kind>,
    /// Ticks in the consent dialog. Empty means it is closed.
    pub(crate) draft: Option<Consent>,
    pub(crate) hidden: bool,
    /// Started by the link on the site: ask once the account is known.
    pub(crate) open_later: bool,
    pub(crate) message: String,
}

#[derive(Default, Deserialize)]
pub(crate) struct Reply {
    token: Option<String>,
    #[serde(rename = "loginToken")]
    login_token: Option<String>,
    #[serde(default)]
    collected: Collected,
    profile: Option<Person>,
}

impl Reply {
    pub(crate) fn paired(&self) -> bool {
        self.token.as_deref().and_then(site_bearer).is_some()
            && self.login_token.as_deref().and_then(site_bearer).is_some()
            && self.token != self.login_token
            && self.profile.as_ref().is_some_and(|profile| !profile.handle.is_empty())
    }

    pub(crate) fn belongs_to(&self, handle: &str) -> bool {
        self.profile.as_ref().is_some_and(|profile| profile.handle == handle)
    }
}

struct Job {
    origin: &'static str,
    token: String,
    changes: Map<String, Value>,
    activity: Option<Value>,
    refresh: bool,
    disconnect: bool,
}

#[derive(Debug, PartialEq)]
enum Failure {
    /// The site no longer accepts this computer.
    Revoked,
    Rejected,
    Offline,
}

async fn call(client: &reqwest::Client, method: reqwest::Method, url: String, auth: HeaderValue, body: &Value) -> Result<Reply, Failure> {
    let response = client
        .request(method, url)
        .header("Authorization", auth)
        .json(body)
        .send()
        .await
        .map_err(|_| Failure::Offline)?;
    match response.status().as_u16() {
        200 => response.json().await.map_err(|_| Failure::Offline),
        204 => Ok(Reply::default()),
        401 => Err(Failure::Revoked),
        400 => Err(Failure::Rejected),
        _ => Err(Failure::Offline),
    }
}

async fn deliver(job: Job) -> Result<Reply, Failure> {
    let Job { origin, token, changes, activity, refresh, disconnect } = job;
    let mut builder = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(15));
    if origin != crate::web_login::ORIGIN {
        builder = builder.no_proxy();
    }
    let client = builder.build().map_err(|_| Failure::Offline)?;
    let bearer = site_bearer(&token).ok_or(Failure::Revoked)?;
    let mut answer = Reply::default();
    if !changes.is_empty() {
        answer = call(&client, reqwest::Method::POST, format!("{origin}/auth/app/collect"), bearer.clone(), &Value::Object(changes)).await?;
    } else if refresh && !disconnect {
        // No changes, only the name and the picture.
        answer = call(&client, reqwest::Method::POST, format!("{origin}/auth/app/collect"), bearer.clone(), &json!({})).await?;
    }
    if disconnect {
        return call(&client, reqwest::Method::DELETE, format!("{origin}/auth/app"), bearer, &json!({})).await;
    } else if let Some(activity) = activity {
        answer = call(&client, reqwest::Method::POST, format!("{origin}/auth/app/activity"), bearer, &activity).await?;
    }
    Ok(answer)
}

fn keyring(account: &str) -> Result<keyring::Entry, keyring::Error> {
    keyring::Entry::new("mashiro.music", &format!("site-{account}"))
}

fn login_keyring(account: &str) -> Result<keyring::Entry, keyring::Error> {
    keyring::Entry::new("mashiro.music", &format!("site-login-{account}"))
}

#[derive(Deserialize, Serialize)]
struct BrowserKey {
    app_fingerprint: String,
    login_token: String,
}

fn app_fingerprint(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

fn load_login_key(account: &str, app_token: &str) -> Option<String> {
    let json = login_keyring(account).and_then(|entry| entry.get_password()).ok()?;
    let key: BrowserKey = serde_json::from_str(&json).ok()?;
    (key.app_fingerprint == app_fingerprint(app_token)
        && key.login_token != app_token
        && site_bearer(&key.login_token).is_some()).then_some(key.login_token)
}

fn clear_keys(account: &str) {
    let _ = keyring(account).and_then(|entry| entry.delete_credential());
    let _ = login_keyring(account).and_then(|entry| entry.delete_credential());
}

impl App {
    /// Opening a pairing link is explicitly initiated on this computer.
    pub(crate) fn open_site_pairing(&mut self, path: &str) -> bool {
        let Some(account) = self.social_account() else { return false };
        if self.social.account != account {
            self.social = Social { account, ..Default::default() };
        }
        if webbrowser::open(&format!("{}{path}", site_origin())).is_err() {
            self.social.message = "Не удалось открыть сайт в браузере.".into();
            return false;
        }
        self.social.link_until = Some(Instant::now() + LINK_WINDOW);
        true
    }

    pub(crate) fn pairing_armed(&self) -> bool {
        self.social_account().is_some_and(|account| account == self.social.account)
            && self.social.link_until.is_some_and(|until| until > Instant::now())
    }

    pub(crate) fn cancel_site_pairing(&mut self) {
        self.social.link_until = None;
    }

    pub(crate) fn begin_site_link(&mut self) -> Option<(String, Option<String>)> {
        let account = self.social_account()?;
        if !self.pairing_armed() || self.social.busy {
            return None;
        }
        let previous = self.social.token.clone()
            .or_else(|| keyring(&account).and_then(|entry| entry.get_password()).ok());
        self.social.link_until = None;
        self.social.busy = true;
        self.social.linking = true;
        Some((account, previous))
    }

    pub(crate) fn end_site_link(&mut self, account: String, handle: &str, reply: Option<Reply>) -> Result<(), &'static str> {
        if self.social_account().as_deref() != Some(account.as_str()) {
            if let Some(token) = reply.and_then(|reply| reply.token) {
                self.discard_site_key(token);
            }
            return Err("Аккаунт в приложении изменился. Начните привязку заново.");
        }
        self.social.busy = false;
        self.social.linking = false;
        if self.social.leaving {
            if let Some(token) = reply.and_then(|reply| reply.token) {
                self.discard_site_key(token);
            }
            return Err("Привязка отменена.");
        }
        let Some(reply) = reply else { return Err("Сайт не выдал ключи приложения.") };
        if !reply.belongs_to(handle) {
            if let Some(token) = reply.token {
                self.discard_site_key(token);
            }
            return Err("Профиль изменился во время привязки. Начните заново.");
        }
        let Some(token) = reply.token else { return Err("Сайт не выдал ключ приложения.") };
        let Some(login_token) = reply.login_token else {
            self.discard_site_key(token);
            return Err("Сайт не выдал ключ входа.");
        };
        let previous = self.bound_site_token().filter(|old| old != &token);
        // Persist an opt-out before installing the new app key. A crash or
        // failed preference write must not carry old consent to a new profile.
        self.prefs.social.insert(account.clone(), Consent { answered: true, ..Default::default() });
        self.prefs.site_people.remove(&account);
        if self.try_save_prefs().is_err() {
            clear_keys(&account);
            self.discard_site_key(token);
            self.social = Social { account, token_read: true, ..Default::default() };
            return Err("Не удалось сохранить настройки приватности. Привязка отменена.");
        }
        // Write the login key with the fingerprint of its matching app key. An
        // interruption between writes cannot cross-bind keys from two profiles.
        let browser_key = BrowserKey { app_fingerprint: app_fingerprint(&token), login_token: login_token.clone() };
        let saved = serde_json::to_string(&browser_key).ok().is_some_and(|encoded| {
            login_keyring(&account).and_then(|entry| entry.set_password(&encoded)).is_ok()
                && keyring(&account).and_then(|entry| entry.set_password(&token)).is_ok()
        });
        if !saved {
            clear_keys(&account);
            self.discard_site_key(token);
            self.social = Social { account, token_read: true, ..Default::default() };
            return Err("Не удалось сохранить ключи в системном хранилище. Проверьте его и повторите привязку.");
        }
        self.prefs.social.insert(account.clone(), Consent {
            answered: true,
            account: true,
            ..Default::default()
        });
        if let Some(person) = reply.profile {
            self.prefs.site_people.insert(account.clone(), person);
        }
        if self.try_save_prefs().is_err() {
            clear_keys(&account);
            self.discard_site_key(token);
            self.prefs.site_people.remove(&account);
            self.prefs.social.insert(account.clone(), Consent { answered: true, ..Default::default() });
            self.social = Social { account, token_read: true, ..Default::default() };
            return Err("Не удалось сохранить привязку. Проверьте настройки приложения и повторите попытку.");
        }
        self.social = Social {
            account,
            token: Some(token),
            login_token: Some(login_token),
            token_read: true,
            refreshed: Some(Instant::now()),
            ..Default::default()
        };
        self.social_requests(&reply.collected);
        if let Some(previous) = previous {
            // The new web session must not delete another profile's device.
            // Explicit replacement lets the prior device key revoke itself.
            self.discard_site_key(previous);
        }
        Ok(())
    }

    fn discard_site_key(&self, token: String) {
        let job = Job {
            origin: site_origin(),
            token,
            changes: Map::new(),
            activity: None,
            refresh: false,
            disconnect: true,
        };
        self.task(async move { let _ = deliver(job).await; Ok(()) }, |_, _| {});
    }

    pub(crate) fn disconnect_site(&mut self) {
        let Some(account) = self.social_account() else { return };
        self.prefs.social.insert(account.clone(), Consent { answered: true, ..Default::default() });
        self.prefs.site_people.remove(&account);
        self.social.changes.clear();
        self.social.asked.clear();
        self.social.draft = None;
        self.social.retry = None;
        self.social.link_until = None;
        self.social.leaving = true;
        self.social.message = "Отвязываем приложение…".into();
        self.save_prefs();
        self.ctx.request_repaint();
    }

    /// Answers are kept per Yandex account, and a local site never shares them with the real one.
    pub(crate) fn social_account(&self) -> Option<String> {
        (self.uid > 0).then(|| {
            if site_origin() == crate::web_login::ORIGIN {
                self.uid.to_string()
            } else {
                format!("local-{}", self.uid)
            }
        })
    }

    pub(crate) fn social_consent(&self) -> Option<Consent> {
        let account = self.social_account()?;
        Some(self.prefs.social.get(&account).cloned().unwrap_or_default())
    }

    /// The profile on the site, if the person joined it with this app.
    pub(crate) fn site_person(&self) -> Option<&Person> {
        let account = self.social_account()?;
        if self.social.account == account && self.social.token_read && self.social.token.is_none() {
            return None;
        }
        self.prefs.social.get(&account).filter(|consent| consent.account)?;
        self.prefs.site_people.get(&account).filter(|person| !person.handle.is_empty())
    }

    /// The key of this computer at the site, for passes to rooms.
    pub(crate) fn site_token(&self) -> Option<String> {
        self.site_person()?;
        self.bound_site_token()
    }

    pub(crate) fn bound_site_token(&self) -> Option<String> {
        let account = self.social_account()?;
        if self.social.account == account && self.social.token_read {
            return self.social.token.clone();
        }
        keyring(&account).and_then(|entry| entry.get_password()).ok()
            .filter(|token| site_bearer(token).is_some())
    }

    pub(crate) fn site_login_token(&self) -> Option<String> {
        if !self.social_consent().is_some_and(|consent| consent.connected()) || self.social.leaving {
            return None;
        }
        let app_token = self.bound_site_token()?;
        let account = self.social_account()?;
        if self.social.account == account && self.social.token_read {
            return self.social.login_token.clone();
        }
        load_login_key(&account, &app_token)
    }

    /// A failed browser sign-in need not interrupt valid access to activity/profile endpoints.
    pub(crate) fn clear_site_login_token(&mut self, account: &str, rejected: &str) {
        if self.social_account().as_deref() == Some(account)
            && self.site_login_token().as_deref() == Some(rejected)
        {
            self.social.login_token = None;
            let _ = login_keyring(account).and_then(|entry| entry.delete_credential());
        }
    }

    /// The person allowed or stopped something. The site hears about it at once.
    pub(crate) fn set_social_consent(&mut self, next: Consent) {
        let Some(account) = self.social_account() else { return };
        let before = self.social_consent().unwrap_or_default();
        for kind in Kind::ALL {
            if next.get(kind) != before.get(kind) {
                self.social.changes.insert(kind.key().into(), next.get(kind).into());
            }
        }
        self.social.retry = None;
        self.social.message.clear();
        self.social.leaving = before.connected() && !next.connected();
        if next.account != before.account {
            self.social.refreshed = None;
            self.prefs.site_people.remove(&account);
        }
        self.prefs.social.insert(account, Consent { answered: true, ..next });
        self.save_prefs();
        self.ctx.request_repaint();
    }

    pub(crate) fn refuse_social(&mut self, kind: Kind) {
        let Some(mut consent) = self.social_consent() else { return };
        consent.refuse(kind);
        self.set_social_consent(consent);
    }

    /// `mashiro://activity`, the button on the site: opens the question, never answers it.
    pub(crate) fn ask_social(&mut self) {
        self.social.draft = self.social_consent();
        self.social.open_later = self.social.draft.is_none();
    }

    pub(crate) fn tick_social(&mut self, ctx: &Context) {
        let Some(account) = self.social_account() else {
            self.social = Social { open_later: self.social.open_later, ..Default::default() };
            return;
        };
        if self.social.account != account {
            let open = self.social.open_later;
            let offer_link = self.social.offer_link;
            self.social = Social { account: account.clone(), offer_link, ..Default::default() };
            if open {
                self.ask_social();
            }
        }
        let consent = self.social_consent().unwrap_or_default();
        if !self.social.token_read {
            self.social.token_read = true;
            self.social.token = keyring(&account).and_then(|entry| entry.get_password()).ok()
                .filter(|token| site_bearer(token).is_some());
            self.social.login_token = self.social.token.as_deref().and_then(|app_token| load_login_key(&account, app_token));
        }
        let Some(token) = self.social.token.clone() else {
            // Opt-in settings are not permission to authenticate as this device. Pairing is
            // required and no activity is buffered or sent before the site issues a key.
            if self.social.leaving {
                clear_keys(&account);
                self.social.leaving = false;
                self.social.message.clear();
            } else if consent.connected() && !self.social.linking && self.social.message.is_empty() {
                self.social.message = "Чтобы включить связь с сайтом, привяжите приложение по одноразовому коду.".into();
            }
            return;
        };
        let playing = self.playing() && !self.preview_active();
        let track = if playing { self.current().and_then(Track::new) } else { None };

        let now = Instant::now();
        let elapsed = self.social.clock.replace(now).map_or(0., |last| (now - last).as_secs_f64());
        let hidden = self.social.hidden;
        if let Some(track) = track.clone().filter(|_| !hidden && (consent.history || consent.stats)) {
            // A long gap is sleep, not music.
            let heard = if elapsed <= 6. { elapsed } else { 0. };
            self.social.meter.hear(self.player.serial, track, heard);
        }

        let disconnect = !consent.connected();
        if disconnect && self.social.changes.is_empty() && !self.social.leaving {
            return;
        }
        ctx.request_repaint_after(HEARTBEAT);
        if self.social.busy || self.social.retry.is_some_and(|at| now < at) {
            return;
        }
        let shown = track.filter(|_| consent.listening && !hidden);
        let shown_id = shown.as_ref().map(|track| track.id.clone());
        let since = self.social.sent.map(|at| now - at);
        let period = if !hidden && (consent.online || consent.listening || playing) { HEARTBEAT } else { QUIET };
        let changed = consent.listening && shown_id != self.social.sent_track
            && since.is_none_or(|passed| passed >= Duration::from_secs(4));
        let due = consent.any() && ((!hidden && since.is_none_or(|passed| passed >= period)) || changed);
        // The account alone never reports that the app is open.
        let refresh = consent.account && self.social.refreshed.is_none_or(|at| now - at >= QUIET);
        if !due && !refresh && self.social.changes.is_empty() && !self.social.leaving {
            return;
        }
        let listened = if disconnect { vec![] } else { self.social.meter.take() };
        let changes = std::mem::take(&mut self.social.changes);
        let job = Job {
            origin: site_origin(),
            token: token.clone(),
            changes: changes.clone(),
            activity: (due && !disconnect).then(|| json!({ "playing": shown, "listened": listened })),
            refresh: refresh && !due,
            disconnect,
        };
        let sent_activity = job.activity.is_some();
        self.social.busy = true;
        self.task(async move { Ok(deliver(job).await) }, move |app, result| {
            let Ok(result) = result else { return };
            // Never mutate a newer binding or another account from an earlier request.
            if app.social_account().as_deref() != Some(account.as_str())
                || app.social.account != account
                || app.social.token.as_deref() != Some(token.as_str())
            {
                return;
            }
            app.social.busy = false;
            if app.social.leaving && !disconnect {
                return;
            }
            let now = Instant::now();
            match result {
                Ok(reply) => {
                    if disconnect {
                        clear_keys(&account);
                        app.social.leaving = false;
                        app.social.token = None;
                        app.social.login_token = None;
                        app.social.meter = Meter::default();
                    }
                    app.social.refreshed = Some(now);
                    app.meet(reply.profile);
                    if sent_activity {
                        app.social.sent = Some(now);
                        app.social.sent_track = shown_id;
                    } else {
                        app.social.meter.put_back(listened);
                    }
                    app.social.message.clear();
                    app.social_requests(&reply.collected);
                }
                Err(Failure::Revoked) => {
                    clear_keys(&account);
                    app.social = Social {
                        account: account.clone(),
                        token_read: true,
                        message: "Этот компьютер отключён от профиля на сайте. При необходимости привяжите его заново.".into(),
                        ..Default::default()
                    };
                    app.prefs.site_people.remove(&account);
                    app.prefs.social.insert(account, Consent { answered: true, ..Default::default() });
                    app.save_prefs();
                }
                Err(failure) => {
                    // Newer answers win over the ones that did not arrive.
                    for (key, value) in changes {
                        app.social.changes.entry(key).or_insert(value);
                    }
                    if failure == Failure::Offline {
                        app.social.meter.put_back(listened);
                    }
                    app.social.retry = Some(now + HEARTBEAT);
                    app.social.message = "Сайт пока не отвечает. Попробуем ещё раз через минуту.".into();
                }
            }
        });
    }

    fn meet(&mut self, person: Option<Person>) {
        let Some(person) = person.filter(|_| self.social_consent().is_some_and(|c| c.account)) else { return };
        let known = self.prefs.site_people.get(&self.social.account);
        if known != Some(&person) {
            self.prefs.site_people.insert(self.social.account.clone(), person);
            self.save_prefs();
        }
    }

    fn social_requests(&mut self, site: &Collected) {
        if site.is_empty() || !self.social.changes.is_empty() {
            return;
        }
        let Some(mut consent) = self.social_consent() else { return };
        let before = consent.clone();
        self.social.asked = consent.requested(site);
        // Turned off on the site: stop here as well.
        for kind in Kind::ALL {
            if consent.get(kind) && site.get(kind.key()).and_then(Value::as_bool) == Some(false) {
                consent.set(kind, false);
            }
        }
        if consent != before {
            self.prefs.social.insert(self.social.account.clone(), consent);
            self.save_prefs();
        }
    }
}

/// Opens the consent dialog in the copy that is already running.
pub(crate) async fn forward() -> bool {
    if !argument() {
        return false;
    }
    let Ok(client) = crate::network::builder().no_proxy().timeout(Duration::from_secs(2)).build() else {
        return false;
    };
    client
        .post("http://127.0.0.1:39761/activity")
        .header("Origin", crate::web_login::ORIGIN)
        .send()
        .await
        .is_ok_and(|response| response.status().as_u16() == 202)
}

pub(crate) fn argument() -> bool {
    std::env::args_os()
        .nth(1)
        .is_some_and(|url| url == "mashiro://activity" || url == "mashiro://activity/")
}

pub(crate) fn opened() -> Update {
    Box::new(|app| {
        app.tray_action("show");
        app.ask_social();
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dto(id: &str) -> crate::TrackDto {
        crate::TrackDto {
            id: id.into(),
            title: "Song".into(),
            artists: vec![crate::ArtistDto { id: "1".into(), name: "Band".into(), cover_url: None }],
            cover_url: Some("//avatars.yandex.net/get-music-content/1/200x200".into()),
            ..Default::default()
        }
    }

    #[test]
    fn nothing_is_allowed_until_answered() {
        let consent: Consent = serde_json::from_str("{}").unwrap();
        assert!(!consent.answered && !consent.connected());
        // An answer given before the shared account existed is not a permission for it.
        let old: Consent = serde_json::from_str(r#"{"answered":true,"online":true}"#).unwrap();
        assert!(old.connected() && !old.account);
        assert!(crate::Prefs::default().social.is_empty());
    }

    #[test]
    fn only_catalogue_tracks_can_be_sent() {
        let track = Track::new(&dto("42:7")).unwrap();
        assert_eq!(track.id, "42");
        assert_eq!(track.cover.as_deref(), Some("https://avatars.yandex.net/get-music-content/1/200x200"));
        for id in ["local:C:/Музыка/личное.mp3", "neuro:1", "", "42:", "room-1"] {
            assert!(Track::new(&dto(id)).is_none(), "{id}");
        }
    }

    #[test]
    fn meter_counts_a_track_once_and_loses_nothing_on_failure() {
        let track = Track::new(&dto("42")).unwrap();
        let mut meter = Meter::default();
        for _ in 0..20 {
            meter.hear(1, track.clone(), 1.);
        }
        let first = meter.take();
        assert_eq!((first[0].seconds, first[0].counted), (20, false));
        meter.put_back(first);
        for _ in 0..20 {
            meter.hear(1, track.clone(), 1.);
        }
        meter.hear(2, track.clone(), 5.);
        let list: Vec<_> = meter.take().iter().map(|item| (item.seconds, item.counted)).collect();
        assert_eq!(list, [(20, false), (20, true), (5, false)]);
        assert!(meter.take().is_empty());
        for serial in 0..200 {
            meter.hear(serial, track.clone(), 2.);
        }
        assert_eq!(meter.take().len(), 50);
    }

    #[test]
    fn the_site_can_ask_but_not_decide() {
        let site = |on: bool| json!({ "online": true, "history": on }).as_object().unwrap().clone();
        let mut consent = Consent { answered: true, online: true, ..Default::default() };
        assert_eq!(consent.requested(&site(true)), [Kind::History]);
        assert!(!consent.history);
        consent.refuse(Kind::History);
        assert!(consent.requested(&site(true)).is_empty());
        // Turned off and on again at the site: a new question.
        assert!(consent.requested(&site(false)).is_empty());
        assert_eq!(consent.requested(&site(true)), [Kind::History]);
    }
}

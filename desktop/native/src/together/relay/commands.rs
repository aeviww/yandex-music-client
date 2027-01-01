use crate::together::account::Access;
use crate::together::Events;
use serde_json::Value;
use tokio::sync::mpsc::unbounded_channel;

use super::client::{self, Intent, Options};
use super::{crypto, keys, Outgoing, RelayState, RelayStatus, DEFAULT_NICK, NICK_LIMIT};

fn clean_nick(nick: &str) -> String {
    let trimmed = nick.trim();
    if trimmed.is_empty() {
        return DEFAULT_NICK.to_string();
    }

    trimmed.chars().take(NICK_LIMIT).collect()
}

fn host_part(hostport: &str) -> &str {
    let host = hostport.split('/').next().unwrap_or(hostport);
    if let Some(rest) = host.strip_prefix('[') {
        return rest.split(']').next().unwrap_or(rest);
    }

    match host.rfind(':') {
        Some(index)
            if !host[..index].contains(':')
                && host[index + 1..].chars().all(|c| c.is_ascii_digit()) =>
        {
            &host[..index]
        }
        _ => host,
    }
}

fn is_local_host(host: &str) -> bool {
    if host.eq_ignore_ascii_case("localhost") {
        return true;
    }

    if let Ok(v4) = host.parse::<std::net::Ipv4Addr>() {
        return v4.is_loopback() || v4.is_private() || v4.is_link_local();
    }

    if let Ok(v6) = host.parse::<std::net::Ipv6Addr>() {
        return v6.is_loopback();
    }

    false
}

pub fn clean_address(address: &str) -> Result<String, String> {
    let trimmed = address.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(String::from("адрес сервера не задан"));
    }

    let full = if trimmed.starts_with("ws://") || trimmed.starts_with("wss://") {
        trimmed.to_string()
    } else if let Some(rest) = trimmed.strip_prefix("https://") {
        format!("wss://{rest}")
    } else if let Some(rest) = trimmed.strip_prefix("http://") {
        format!("ws://{rest}")
    } else if is_local_host(host_part(trimmed)) {
        format!("ws://{trimmed}")
    } else {
        format!("wss://{trimmed}")
    };

    let mut url = url::Url::parse(&full).map_err(|_| "Неверный адрес релея")?;
    let host = url.host_str().ok_or("Не указан сервер комнаты")?;
    if !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err("Укажи адрес сервера без параметров и данных входа".into());
    }
    if url.scheme() == "ws" && !is_local_host(host.trim_matches(['[', ']'])) {
        return Err("Для сервера вне локальной сети нужен адрес wss://".into());
    }
    if !url.path().ends_with("/ws") {
        let path = format!("{}/ws", url.path().trim_end_matches('/'));
        url.set_path(&path);
    }
    Ok(url.into())
}

fn start(
    app: &Events,
    relay: &RelayState,
    address: &str,
    nick: &str,
    invite: String,
    site: Option<Access>,
    intent: Intent,
) -> Result<RelayStatus, String> {
    let phrase = match keys::load()? {
        Some(phrase) => phrase,
        // The account answers who the person is, so the key of the device can appear by itself.
        None if site.is_some() => keys::create(12)?,
        None => return Err(String::from("сначала создайте или введите сид-фразу")),
    };

    let address = clean_address(address)?;
    let nick = clean_nick(nick);

    crypto::secrets(&invite)?;

    let (sender, orders) = unbounded_channel();
    let waiting = RelayStatus {
        address: address.clone(),
        invite: invite.clone(),
        nick: nick.clone(),
        ..RelayStatus::default()
    };

    let epoch = relay.begin(sender, waiting.clone());

    let options = Options {
        address,
        invite,
        nick,
        phrase,
        site,
        intent,
    };

    let task_app = app.clone();
    let task_relay = relay.clone();
    tokio::spawn(async move {
        client::run(task_app, task_relay, options, orders, epoch).await;
    });

    Ok(waiting)
}

pub fn together_relay_create(
    app: Events,
    state: &RelayState,
    address: String,
    nick: String,
    invite: Option<String>,
    site: Option<Access>,
) -> Result<RelayStatus, String> {
    let invite = match invite {
        Some(code) if !code.trim().is_empty() => code.trim().to_string(),
        _ => crypto::fresh_invite(),
    };

    start(&app, state, &address, &nick, invite, site, Intent::Create)
}

pub fn together_relay_join(
    app: Events,
    state: &RelayState,
    address: String,
    nick: String,
    invite: String,
    site: Option<Access>,
) -> Result<RelayStatus, String> {
    let invite = invite.trim().to_string();
    if invite.is_empty() {
        return Err(String::from("код приглашения не задан"));
    }

    start(&app, state, &address, &nick, invite, site, Intent::Join)
}

pub fn together_relay_send(state: &RelayState, payload: Value) -> Result<(), String> {
    state.send(Outgoing::Payload(Box::new(payload)))
}

pub fn together_relay_handoff(state: &RelayState, to: u64) -> Result<(), String> {
    state.send(Outgoing::Handoff(to))
}

use super::{site_bearer, site_origin, valid_ticket, ORIGIN};
use serde::Deserialize;
use std::io;
use std::time::Duration;

#[derive(Deserialize)]
pub(super) struct PairProfile {
    pub(super) name: String,
    pub(super) handle: String,
}

impl PairProfile {
    fn valid(&self) -> bool {
        !self.name.trim().is_empty()
            && self.name.chars().count() <= 100
            && !self.name.chars().any(char::is_control)
            && !self.handle.is_empty()
            && self.handle.len() <= 64
            && self.handle.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
    }
}

pub(super) async fn preview(origin: &'static str, ticket: String) -> io::Result<(u16, Option<PairProfile>)> {
    check(origin, &ticket)?;
    let response = client(origin).map_err(io::Error::other)?
        .post(format!("{origin}/auth/app/connect/preview"))
        .json(&serde_json::json!({ "ticket": ticket }))
        .send().await.map_err(io::Error::other)?;
    let status = response.status().as_u16();
    if status != 200 {
        return Ok((status, None));
    }
    let body = crate::network::bounded_text(response, 4096).await.map_err(io::Error::other)?;
    let profile = serde_json::from_str::<PairProfile>(&body).map_err(io::Error::other)?;
    if !profile.valid() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid pairing profile"));
    }
    Ok((status, Some(profile)))
}

pub(super) async fn approve(
    origin: &'static str,
    ticket: String,
    login_token: String,
) -> io::Result<u16> {
    check(origin, &ticket)?;
    let bearer = site_bearer(&login_token)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid site login key"))?;
    let response = client(origin).map_err(io::Error::other)?
        .post(format!("{origin}/auth/desktop/approve"))
        .header("Authorization", bearer)
        .json(&serde_json::json!({ "ticket": ticket }))
        .send()
        .await.map_err(io::Error::other)?;
    Ok(response.status().as_u16())
}

pub(super) async fn connect(
    origin: &'static str,
    ticket: String,
    previous_token: Option<String>,
) -> io::Result<(u16, Option<crate::social::Reply>)> {
    check(origin, &ticket)?;
    let device = match std::env::consts::OS {
        "windows" => "Windows",
        "macos" => "macOS",
        _ => "Linux",
    };
    let response = client(origin).map_err(io::Error::other)?
        .post(format!("{origin}/auth/app/connect"))
        .json(&serde_json::json!({ "ticket": ticket, "device": device,
            "previousToken": previous_token.filter(|key| valid_ticket(key.as_bytes())) }))
        .send()
        .await.map_err(io::Error::other)?;
    if response.status().as_u16() == 200 {
        let body = crate::network::bounded_text(response, 16384).await.map_err(io::Error::other)?;
        let reply = serde_json::from_str::<crate::social::Reply>(&body).map_err(io::Error::other)?;
        if !reply.paired() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid pairing credentials"));
        }
        Ok((204, Some(reply)))
    } else {
        Ok((response.status().as_u16(), None))
    }
}

fn check(origin: &str, ticket: &str) -> io::Result<()> {
    if origin == site_origin() && valid_ticket(ticket.as_bytes()) {
        Ok(())
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid pairing origin or ticket"))
    }
}

fn client(origin: &str) -> Result<reqwest::Client, reqwest::Error> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(15));
    if origin == ORIGIN {
        client
    } else {
        client.no_proxy()
    }
    .build()
}

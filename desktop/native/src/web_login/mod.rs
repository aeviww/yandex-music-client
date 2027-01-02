mod approval;
mod dialog;
pub(crate) mod link;
mod listener;

pub(crate) use listener::listen;
use std::time::{Duration, Instant};
use tokio::sync::oneshot;

pub(crate) const ORIGIN: &str = "https://themashiro.cv";
#[cfg(debug_assertions)]
const LOCAL_ORIGIN: &str = "http://127.0.0.1:3000";

pub(crate) struct Request {
    origin: &'static str,
    ticket: String,
    link: bool,
    result: Option<oneshot::Sender<u16>>,
    expires: Instant,
    stage: Stage,
    profile: Option<approval::PairProfile>,
}

/// Where the request is: the person sees the outcome in the app, not only in the browser.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Confirm,
    CheckingProfile,
    Sending,
    Done,
    Failed(&'static str),
}

/// The website this build talks to. Debug builds use the local copy unless `MASHIRO_LOCAL_SITE=0`.
pub(crate) fn site_origin() -> &'static str {
    #[cfg(debug_assertions)]
    if std::env::var("MASHIRO_LOCAL_SITE").as_deref() != Ok("0") {
        return LOCAL_ORIGIN;
    }
    ORIGIN
}

impl Request {
    fn new(origin: &'static str, ticket: String, result: Option<oneshot::Sender<u16>>) -> Self {
        Self {
            origin,
            ticket,
            link: false,
            result,
            expires: Instant::now() + Duration::from_secs(120),
            stage: Stage::Confirm,
            profile: None,
        }
    }
}

impl Request {
    fn finished(&self) -> bool {
        matches!(self.stage, Stage::Done | Stage::Failed(_))
    }
}

fn local_login_enabled() -> bool {
    cfg!(debug_assertions) && std::env::var("MASHIRO_LOCAL_WEB_LOGIN").as_deref() == Ok("1")
}

fn valid_ticket(ticket: &[u8]) -> bool {
    ticket.len() == 43
        && ticket
            .iter()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
}

/// Site-only keys are opaque 32-byte random values, distinct from music credentials.
pub(crate) fn site_bearer(token: &str) -> Option<reqwest::header::HeaderValue> {
    if !valid_ticket(token.as_bytes()) {
        return None;
    }
    let mut value = reqwest::header::HeaderValue::from_str(&format!("Bearer {token}")).ok()?;
    value.set_sensitive(true);
    Some(value)
}

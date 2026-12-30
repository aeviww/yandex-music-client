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
    result: Option<oneshot::Sender<u16>>,
    expires: Instant,
}

impl Request {
    fn new(origin: &'static str, ticket: String, result: Option<oneshot::Sender<u16>>) -> Self {
        Self {
            origin,
            ticket,
            result,
            expires: Instant::now() + Duration::from_secs(120),
        }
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

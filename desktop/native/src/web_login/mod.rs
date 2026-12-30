mod approval;
mod dialog;
mod listener;

pub(crate) use listener::listen;
use tokio::sync::oneshot;

pub(crate) const ORIGIN: &str = "https://themashiro.cv";

pub(crate) struct Request {
    ticket: String,
    result: oneshot::Sender<u16>,
}

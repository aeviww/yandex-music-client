mod ai;
mod auth;
mod catalog;
mod downloads;
mod library;
mod lyrics;
mod local;
mod playback;
mod radio;
mod queues;
pub use queues::*;
mod clips;
mod sections;
mod share;
mod stats;
mod system;

pub use ai::*;
pub use auth::*;
pub use catalog::*;
pub use downloads::*;
pub use library::*;
pub use lyrics::*;
pub use local::*;
pub use playback::*;
pub use radio::*;
pub use sections::*;
pub use share::*;
pub use stats::*;
pub use system::*;

pub(crate) const DEFAULT_STATION: &str = "user:onyourwave";

#[derive(serde::Serialize)]
pub struct Ok_ {
    pub ok: bool,
}

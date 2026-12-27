pub mod commands;
mod guest;
mod host;
mod log;
mod state;
mod wire;

use crate::together::Events;
pub use state::{Mode, PeerInfo, DEFAULT_PORT, HOST_ID};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

#[derive(Clone)]
pub struct Lan {
    state: Arc<state::TogetherState>,
    events: Events,
    cancelled: Arc<AtomicBool>,
}

impl Lan {
    pub fn new(events: Events) -> Self {
        Self {
            state: Arc::default(),
            events,
            cancelled: Arc::default(),
        }
    }

    pub fn stop(&self) {
        self.cancelled.store(true, Ordering::Release);
        commands::shutdown(self);
    }

    fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
}

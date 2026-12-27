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

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Context;
    use serde_json::json;
    use std::{net::TcpListener, time::Duration};

    #[test]
    fn loopback_room_exchanges_playback_and_readiness() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let (events, host_events) = Events::channel(Context::default());
        let host = Lan::new(events);
        commands::start_host(host.clone(), "host".into(), listener).unwrap();
        let (events, guest_events) = Events::channel(Context::default());
        let guest = Lan::new(events);
        commands::together_join(guest.clone(), address, "guest".into()).unwrap();

        let event = || host_events.recv_timeout(Duration::from_secs(3)).unwrap();
        while event().kind != "together://joined" {}
        assert_eq!(commands::together_status(host.clone()).peers.len(), 2);
        let state = json!({"kind":"state","trackId":"1","paused":true,"positionMs":1500});
        commands::together_send(host.clone(), state.clone()).unwrap();
        loop {
            let event = guest_events.recv_timeout(Duration::from_secs(3)).unwrap();
            if event.kind == "together://message" {
                assert_eq!(event.payload["from"], HOST_ID);
                assert_eq!(event.payload["payload"], state);
                break;
            }
        }
        let ready = json!({"kind":"ready","trackId":"1","ready":true});
        commands::together_send(guest.clone(), ready.clone()).unwrap();
        loop {
            let event = event();
            if event.kind == "together://message" {
                assert_eq!(event.payload["payload"], ready);
                break;
            }
        }
        host.stop();
        guest.stop();
    }
}

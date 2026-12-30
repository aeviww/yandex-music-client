use crate::audio::Meter;
use std::sync::{atomic::Ordering::Relaxed, mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

#[cfg(target_os = "macos")]
#[path = "ducking/macos.rs"]
mod backend;
#[cfg(windows)]
#[path = "ducking/windows.rs"]
mod backend;
#[cfg(target_os = "linux")]
#[path = "ducking/linux.rs"]
mod backend;

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub enabled: bool,
    pub listen_app: bool,
    pub application: String,
    pub microphone: bool,
    pub threshold_db: i32,
    pub volume: u8,
    pub hold_ms: u32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: false,
            listen_app: true,
            application: "Discord".into(),
            microphone: false,
            threshold_db: -35,
            volume: 25,
            hold_ms: 800,
        }
    }
}
pub fn matches_app(name: &str, selected: &str) -> bool {
    let key = |s: &str| s.trim().to_lowercase().trim_end_matches(".exe").to_owned();
    !selected.trim().is_empty() && key(name) == key(selected)
}
#[derive(Default, Clone)]
pub struct Status {
    pub applications: Vec<String>,
    pub error: Option<String>,
    pub peak: f32,
}
#[derive(Default)]
pub struct Monitor {
    previous: Option<Settings>,
    tx: Option<mpsc::Sender<Settings>>,
    status: Arc<Mutex<Status>>,
}
impl Monitor {
    pub fn status(&self) -> Status {
        self.status.lock().unwrap().clone()
    }
    pub fn sync(&mut self, settings: &Settings, meter: &Arc<Meter>) {
        if self.previous.as_ref() == Some(settings) {
            return;
        }
        self.previous = Some(settings.clone());
        if self.tx.is_none() && settings.enabled {
            let (tx, rx) = mpsc::channel();
            let meter = meter.clone();
            let status = self.status.clone();
            std::thread::spawn(move || worker(rx, status, meter));
            self.tx = Some(tx);
        }
        if let Some(tx) = &self.tx {
            let _ = tx.send(settings.clone());
        }
    }
}

fn attenuation(cfg: &Settings, peak: f32, now: Instant, until: &mut Instant) -> f32 {
    if !cfg.enabled {
        return 0.;
    }
    if peak >= 10f32.powf(cfg.threshold_db.clamp(-65, 0) as f32 / 20.) {
        *until = now + Duration::from_millis(cfg.hold_ms.clamp(50, 10000) as u64);
    }
    if now < *until {
        1. - cfg.volume.min(100) as f32 / 100.
    } else {
        0.
    }
}

fn worker(rx: mpsc::Receiver<Settings>, status: Arc<Mutex<Status>>, meter: Arc<Meter>) {
    while let Ok(mut cfg) = rx.recv() {
        if !cfg.enabled {
            continue;
        }
        let mut until = Instant::now();
        let mut backend = None;
        let mut retry = Instant::now();
        loop {
            let now = Instant::now();
            if backend.is_none() && now >= retry {
                backend = backend::Backend::new();
                retry = now + Duration::from_secs(3);
            }
            let mut state = Status::default();
            if !backend.as_mut().is_some_and(|b| b.sample(&cfg, &mut state)) {
                backend = None;
                state.error = Some("Нет доступа к аудиосистеме".into());
            }
            let level = attenuation(&cfg, state.peak, now, &mut until);
            meter.attenuation.store(level.to_bits(), Relaxed);
            *status.lock().unwrap() = state;
            match rx.recv_timeout(Duration::from_millis(32)) {
                Ok(next) if next.enabled => {
                    cfg = next;
                    until = Instant::now();
                    retry = until;
                }
                Ok(_) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
        meter.attenuation.store(0, Relaxed);
        *status.lock().unwrap() = Status::default();
    }
}
#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
mod backend {
    pub struct Backend;
    impl Backend {
        pub fn new() -> Option<Self> {
            None
        }
        pub fn sample(&mut self, _: &super::Settings, _: &mut super::Status) -> bool {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gain_respects_gate_hold_and_disable() {
        let mut cfg = Settings {
            enabled: true,
            ..Default::default()
        };
        let t = Instant::now();
        let mut until = t;
        assert_eq!(attenuation(&cfg, 0.001, t, &mut until), 0.);
        assert_eq!(attenuation(&cfg, 0.5, t, &mut until), 0.75);
        assert_eq!(
            attenuation(&cfg, 0., t + Duration::from_millis(700), &mut until),
            0.75
        );
        assert_eq!(
            attenuation(&cfg, 0., t + Duration::from_millis(850), &mut until),
            0.
        );
        cfg.enabled = false;
        assert_eq!(attenuation(&cfg, 1., t, &mut until), 0.);
        assert!(matches_app("Discord.exe", "discord"));
        assert!(!matches_app("Discord Canary", "Discord"));
    }
}

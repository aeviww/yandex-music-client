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

#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub enabled: bool,
    pub listen_app: bool,
    /// React to every other program, not only to the chosen ones.
    pub any_app: bool,
    #[serde(alias = "application", deserialize_with = "one_or_many")]
    pub applications: Vec<String>,
    pub microphone: bool,
    /// Empty means the system default.
    pub microphone_name: String,
    pub threshold_db: i32,
    pub volume: u8,
    pub hold_ms: u32,
    pub attack_ms: u32,
    pub release_ms: u32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: false,
            listen_app: true,
            any_app: false,
            applications: vec!["Discord".into()],
            microphone: false,
            microphone_name: String::new(),
            threshold_db: -45,
            volume: 25,
            hold_ms: 800,
            attack_ms: 80,
            release_ms: 500,
        }
    }
}
impl Settings {
    pub fn listens_to(&self, name: &str) -> bool {
        self.listen_app && (self.any_app || self.chosen(name))
    }
    pub fn chosen(&self, name: &str) -> bool {
        self.applications.iter().any(|app| matches_app(name, app))
    }
    pub fn toggle(&mut self, name: &str) {
        if self.chosen(name) {
            self.applications.retain(|app| !matches_app(name, app));
        } else {
            self.applications.push(name.into());
        }
    }
}
/// Earlier versions stored a single application name.
fn one_or_many<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum Names {
        One(String),
        Many(Vec<String>),
    }
    Ok(match <Names as serde::Deserialize>::deserialize(d)? {
        Names::One(name) => vec![name],
        Names::Many(names) => names,
    }
    .into_iter()
    .filter(|name| !name.trim().is_empty())
    .collect())
}
/// Compares letters and digits only: «Discord» also stands for DiscordCanary.exe and Discord PTB.
pub fn matches_app(name: &str, selected: &str) -> bool {
    let key = |s: &str| -> String {
        s.trim()
            .to_lowercase()
            .trim_end_matches(".exe")
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect()
    };
    let (name, selected) = (key(name), key(selected));
    !selected.is_empty()
        && (name == selected || selected.len() >= 4 && name.starts_with(&selected))
}
#[derive(Default, Clone)]
pub struct Status {
    /// Programs with an open audio stream and how loud each one is right now.
    pub applications: Vec<(String, f32)>,
    pub error: Option<String>,
    /// Input devices to choose from, when the platform can list them.
    pub microphones: Vec<String>,
    pub microphone: f32,
    pub peak: f32,
    pub active: bool,
}
impl Status {
    /// Backends report raw streams; one program may own several.
    fn collect(&mut self, cfg: &Settings) {
        self.applications.sort_by(|a, b| {
            a.0.to_lowercase().cmp(&b.0.to_lowercase()).then(b.1.total_cmp(&a.1))
        });
        self.applications.dedup_by(|a, b| a.0.eq_ignore_ascii_case(&b.0));
        self.peak = self
            .applications
            .iter()
            .filter(|(name, _)| cfg.listens_to(name))
            .map(|(_, peak)| *peak)
            .fold(if cfg.microphone { self.microphone } else { 0. }, f32::max);
    }
}
pub fn decibels(peak: f32) -> f32 {
    20. * peak.max(0.00001).log10()
}
#[derive(Default)]
pub struct Monitor {
    previous: Option<Settings>,
    tx: Option<mpsc::Sender<Settings>>,
    status: Arc<Mutex<Status>>,
    /// «Проверить» in the settings ducks the music until this moment.
    preview: Arc<Mutex<Option<Instant>>>,
}
impl Monitor {
    pub fn preview(&self) {
        *self.preview.lock().unwrap() = Some(Instant::now() + Duration::from_secs(2));
    }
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
            let preview = self.preview.clone();
            std::thread::spawn(move || worker(rx, status, preview, meter));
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

fn worker(
    rx: mpsc::Receiver<Settings>,
    status: Arc<Mutex<Status>>,
    preview: Arc<Mutex<Option<Instant>>>,
    meter: Arc<Meter>,
) {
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
            state.collect(&cfg);
            if let Some(end) = preview.lock().unwrap().take() {
                until = until.max(end);
            }
            let level = attenuation(&cfg, state.peak, now, &mut until);
            state.active = now < until;
            meter.attack_ms.store(cfg.attack_ms.clamp(5, 2000), Relaxed);
            meter.release_ms.store(cfg.release_ms.clamp(5, 5000), Relaxed);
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
    }
    #[test]
    fn applications_match_by_name_and_survive_the_old_format() {
        assert!(matches_app("Discord.exe", "discord"));
        assert!(matches_app("DiscordCanary", "Discord"));
        assert!(matches_app("Discord PTB", "Discord"));
        assert!(!matches_app("Spotify", "Discord"));
        assert!(!matches_app("vlcstreamer", "vlc"));
        assert!(!matches_app("Discord", " "));
        let old = r#"{"enabled":true,"application":"Zoom","threshold_db":-30}"#;
        let mut cfg: Settings = serde_json::from_str(old).unwrap();
        assert_eq!((cfg.applications.clone(), cfg.threshold_db), (vec!["Zoom".to_string()], -30));
        cfg.toggle("zoom");
        cfg.toggle("Telegram");
        assert_eq!(cfg.applications, ["Telegram"]);
        let again: Settings = serde_json::from_str(&serde_json::to_string(&cfg).unwrap()).unwrap();
        assert!(again == cfg);
    }
    #[test]
    fn only_chosen_sources_count_and_the_loudest_stream_wins() {
        let mut cfg = Settings { enabled: true, ..Default::default() };
        let raw = Status {
            applications: vec![("Discord".into(), 0.1), ("chrome".into(), 0.9), ("Discord".into(), 0.4)],
            microphone: 0.7,
            ..Default::default()
        };
        let mut s = raw.clone();
        s.collect(&cfg);
        assert_eq!((s.applications.len(), s.peak), (2, 0.4));
        cfg.any_app = true;
        let mut s = raw.clone();
        s.collect(&cfg);
        assert_eq!(s.peak, 0.9);
        cfg.listen_app = false;
        cfg.microphone = true;
        let mut s = raw;
        s.collect(&cfg);
        assert_eq!(s.peak, 0.7);
    }
}

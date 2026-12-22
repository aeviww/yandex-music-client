use super::*;
use windows_sys::Win32::UI::{
    Input::KeyboardAndMouse::{
        RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT,
        VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK, VK_MEDIA_STOP,
        VK_VOLUME_DOWN, VK_VOLUME_MUTE, VK_VOLUME_UP,
    },
    WindowsAndMessaging::{PeekMessageW, MSG, PM_REMOVE, WM_HOTKEY},
};
pub const ACTIONS: [&str; 14] = [
    "Воспроизведение / пауза",
    "Без звука",
    "Перемотка вперёд",
    "Перемотка назад",
    "Громкость +",
    "Громкость −",
    "Лайк",
    "Дизлайк",
    "Повтор",
    "Перемешивание",
    "Следующий трек",
    "Предыдущий трек",
    "Текст песни",
    "Очередь",
];
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Binding {
    vk: u16,
    mods: u32,
}
pub type Bindings = [Option<Binding>; ACTIONS.len()];
pub fn defaults() -> Bindings {
    let mut b = [None; ACTIONS.len()];
    b[0] = Some(Binding {
        vk: VK_MEDIA_PLAY_PAUSE,
        mods: 0,
    });
    b[6] = Some(Binding {
        vk: b'L' as u16,
        mods: MOD_CONTROL | MOD_ALT,
    });
    b[10] = Some(Binding {
        vk: VK_MEDIA_NEXT_TRACK,
        mods: 0,
    });
    b[11] = Some(Binding {
        vk: VK_MEDIA_PREV_TRACK,
        mods: 0,
    });
    b
}
pub fn presets() -> [Binding; 7] {
    [
        VK_MEDIA_PLAY_PAUSE,
        VK_MEDIA_NEXT_TRACK,
        VK_MEDIA_PREV_TRACK,
        VK_MEDIA_STOP,
        VK_VOLUME_MUTE,
        VK_VOLUME_UP,
        VK_VOLUME_DOWN,
    ]
    .map(|vk| Binding { vk, mods: 0 })
}
impl Binding {
    fn from_key(key: Key, m: Modifiers) -> Result<Self, &'static str> {
        let mods = (if m.ctrl { MOD_CONTROL } else { 0 })
            | (if m.alt { MOD_ALT } else { 0 })
            | (if m.shift { MOD_SHIFT } else { 0 });
        if mods == 0 {
            return Err("Добавь Ctrl, Alt или Shift");
        }
        let name = key.name();
        let vk = match key {
            Key::ArrowLeft => 0x25,
            Key::ArrowUp => 0x26,
            Key::ArrowRight => 0x27,
            Key::ArrowDown => 0x28,
            Key::Space => 0x20,
            Key::Enter => 0x0D,
            Key::Tab => 0x09,
            Key::Backspace => 0x08,
            Key::Delete => 0x2E,
            Key::Insert => 0x2D,
            Key::Home => 0x24,
            Key::End => 0x23,
            Key::PageUp => 0x21,
            Key::PageDown => 0x22,
            _ if name.len() == 1 && name.as_bytes()[0].is_ascii_alphanumeric() => {
                name.as_bytes()[0].to_ascii_uppercase() as u16
            }
            _ if name.starts_with('F') => name[1..]
                .parse::<u16>()
                .ok()
                .filter(|n| (1..=24).contains(n))
                .map(|n| 0x6F + n)
                .ok_or("Клавиша не поддерживается")?,
            _ => return Err("Клавиша не поддерживается"),
        };
        Ok(Self { vk, mods })
    }
    pub fn label(self) -> String {
        let mut parts = Vec::<String>::new();
        for (bit, name) in [
            (MOD_CONTROL, "Ctrl"),
            (MOD_ALT, "Alt"),
            (MOD_SHIFT, "Shift"),
        ] {
            if self.mods & bit != 0 {
                parts.push(name.into());
            }
        }
        parts.push(match self.vk {
            VK_MEDIA_PLAY_PAUSE => "Media Play/Pause".into(),
            VK_MEDIA_NEXT_TRACK => "Media Next".into(),
            VK_MEDIA_PREV_TRACK => "Media Previous".into(),
            VK_MEDIA_STOP => "Media Stop".into(),
            VK_VOLUME_MUTE => "Volume Mute".into(),
            VK_VOLUME_UP => "Volume Up".into(),
            VK_VOLUME_DOWN => "Volume Down".into(),
            0x25 => "←".into(),
            0x26 => "↑".into(),
            0x27 => "→".into(),
            0x28 => "↓".into(),
            0x20 => "Space".into(),
            0x0D => "Enter".into(),
            0x09 => "Tab".into(),
            0x08 => "Backspace".into(),
            0x2E => "Delete".into(),
            0x2D => "Insert".into(),
            0x24 => "Home".into(),
            0x23 => "End".into(),
            0x21 => "Page Up".into(),
            0x22 => "Page Down".into(),
            0x70..=0x87 => format!("F{}", self.vk - 0x6F),
            0x30..=0x39 | 0x41..=0x5A => char::from_u32(self.vk as u32).unwrap().to_string(),
            n => format!("VK {n}"),
        });
        parts.join(" + ")
    }
}
#[derive(Default)]
pub struct GlobalKeys {
    pub failed: Vec<String>,
    pub capture: Option<usize>,
    pub capture_error: String,
    active: Option<Bindings>,
    revision: u64,
    worker: Option<(mpsc::Sender<()>, std::thread::JoinHandle<()>)>,
}
impl GlobalKeys {
    fn stop(&mut self) {
        if let Some((tx, worker)) = self.worker.take() {
            let _ = tx.send(());
            let _ = worker.join();
        }
    }
}
impl Drop for GlobalKeys {
    fn drop(&mut self) {
        self.stop();
    }
}
impl App {
    pub fn set_global_binding(&mut self, action: usize, binding: Option<Binding>) {
        if let Some(b) = binding {
            if self
                .prefs
                .global_bindings
                .iter()
                .enumerate()
                .any(|(i, v)| i != action && *v == Some(b))
            {
                self.view.keys.capture_error =
                    "Это сочетание уже назначено другому действию".into();
                return;
            }
        }
        self.prefs.global_bindings[action] = binding;
        self.view.keys.capture = None;
        self.view.keys.capture_error.clear();
        self.save_prefs();
        self.ctx.request_repaint();
    }
    pub fn capture_global_key(&mut self, ctx: &Context) -> bool {
        let Some(action) = self.view.keys.capture else {
            return false;
        };
        if self.page != Page::Settings || self.view.section != 10 {
            self.view.keys.capture = None;
            return false;
        }
        let event = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                Event::Key {
                    key,
                    physical_key,
                    modifiers,
                    pressed: true,
                    repeat: false,
                    ..
                } => Some((*key, *physical_key, *modifiers)),
                _ => None,
            })
        });
        if let Some((key, physical, mods)) = event {
            ctx.input_mut(|i| {
                i.consume_key(mods, key);
            });
            if key == Key::Escape {
                self.view.keys.capture = None;
                self.view.keys.capture_error.clear();
            } else {
                match Binding::from_key(physical.unwrap_or(key), mods) {
                    Ok(b) => self.set_global_binding(action, Some(b)),
                    Err(e) => self.view.keys.capture_error = e.into(),
                }
            }
        }
        true
    }
    fn global_action(&mut self, action: usize) {
        match action {
            0 => self.toggle(),
            1 => {
                self.player.muted ^= true;
                self.volume();
            }
            2 | 3 => {
                let delta = if action == 2 { 5000 } else { -5000 };
                let max = self
                    .current()
                    .and_then(|t| t.duration_ms)
                    .unwrap_or(i64::MAX)
                    .max(0);
                self.seek_to((self.pos() + delta).clamp(0, max));
            }
            4 | 5 => {
                let d = if action == 4 { 0.05 } else { -0.05 };
                self.prefs.volume = (self.prefs.volume + d).clamp(0., 1.);
                self.player.muted = false;
                self.volume();
            }
            6 => self.rate_current(false),
            7 => self.rate_current(true),
            8 => self.player.repeat = (self.player.repeat + 1) % 3,
            9 => self.player.shuffle ^= true,
            10 => self.next(false),
            11 => self.play(self.player.index.saturating_sub(1)),
            12 if self.current().is_some() && self.view.full_size.is_none() => {
                if self.page == Page::Lyrics {
                    if let Some((page, title, query)) = self.back.pop() {
                        self.query = query;
                        self.load(page, &title);
                    } else if self.uid != 0 {
                        self.load(Page::Home, "Главное");
                    } else {
                        self.load(Page::Local, "Локальная музыка");
                    }
                } else {
                    self.open(Page::Lyrics, "Текст песни");
                }
            }
            13 if self.uid != 0 && self.view.full_size.is_none() => {
                if self.page == Page::Lyrics || self.page == Page::Settings {
                    if let Some((page, title, query)) = self.back.pop() {
                        self.query = query;
                        self.load(page, &title);
                    } else {
                        self.load(Page::Home, "Главное");
                    }
                }
                self.view.drawer ^= true;
            }
            _ => {}
        }
    }
    pub fn sync_keys(&mut self) {
        let desired = (self.prefs.global_keys && !self.login && self.view.keys.capture.is_none())
            .then_some(self.prefs.global_bindings);
        if desired == self.view.keys.active {
            return;
        }
        self.view.keys.stop();
        self.view.keys.active = desired;
        self.view.keys.failed.clear();
        self.view.keys.revision += 1;
        let revision = self.view.keys.revision;
        let Some(bindings) = desired else { return };
        let (stop, rx) = mpsc::channel();
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        let worker = std::thread::spawn(move || {
            let send = |f: Update| {
                let _ = tx.send(f);
                ctx.request_repaint();
            };
            let mut registered = Vec::new();
            let mut failed = Vec::new();
            for (i, b) in bindings.iter().enumerate() {
                let Some(b) = b else { continue };
                if unsafe {
                    RegisterHotKey(
                        std::ptr::null_mut(),
                        i as i32 + 1,
                        b.mods | MOD_NOREPEAT,
                        b.vk.into(),
                    )
                } != 0
                {
                    registered.push(i as i32 + 1);
                } else {
                    failed.push(format!("{} ({})", ACTIONS[i], b.label()));
                }
            }
            send(Box::new(move |a| {
                if a.view.keys.revision == revision {
                    a.view.keys.failed = failed;
                }
            }));
            while matches!(
                rx.recv_timeout(Duration::from_millis(25)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ) {
                let mut msg = MSG::default();
                while unsafe {
                    PeekMessageW(
                        &mut msg,
                        std::ptr::null_mut(),
                        WM_HOTKEY,
                        WM_HOTKEY,
                        PM_REMOVE,
                    )
                } != 0
                {
                    let key = msg.wParam.saturating_sub(1);
                    send(Box::new(move |a| {
                        if a.view.keys.revision == revision
                            && a.prefs.global_keys
                            && !a.login
                            && a.view.keys.capture.is_none()
                            && a.prefs.global_bindings == bindings
                        {
                            a.global_action(key);
                        }
                    }));
                }
            }
            for id in registered {
                unsafe {
                    UnregisterHotKey(std::ptr::null_mut(), id);
                }
            }
        });
        self.view.keys.worker = Some((stop, worker));
    }
}
#[test]
fn keyboard_binding_roundtrip() {
    let b = Binding::from_key(Key::K, Modifiers::CTRL | Modifiers::SHIFT).unwrap();
    assert_eq!(b.label(), "Ctrl + Shift + K");
    assert_eq!(
        serde_json::from_str::<Binding>(&serde_json::to_string(&b).unwrap()).unwrap(),
        b
    );
    assert!(Binding::from_key(Key::K, Modifiers::NONE).is_err());
    assert_eq!(defaults().iter().flatten().count(), 4);
}

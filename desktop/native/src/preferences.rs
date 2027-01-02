use super::*;

const CLASSIC_ACCENT: [u8; 3] = [255, 40, 133];
const CLASSIC_PADDING: f32 = 40.;

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(super) struct Prefs {
    #[serde(default)]
    pub(super) appearance_version: u8,
    pub(super) app_font: usize,
    pub(super) app_font_file: String,
    pub(super) theme: String,
    /// The style on screen. `base_style` keeps it for built-in themes while an own theme is active.
    pub(super) local_style: ui::studio::LocalStyle,
    pub(super) base_style: ui::studio::LocalStyle,
    pub(super) my_themes: Vec<ui::studio::OwnTheme>,
    pub(super) scale: f32,

    // Read once by `migrate_themes`, never written back.
    #[serde(rename = "catalog_volume", skip_serializing)]
    pub(super) old_catalog_volume: Option<ui::studio::VolumeDisplay>,
    #[serde(rename = "catalog_palette", skip_serializing)]
    pub(super) old_catalog_palette: Option<ui::ThemePalette>,
    #[serde(rename = "catalog_name", skip_serializing)]
    pub(super) old_catalog_name: Option<String>,
    #[serde(rename = "design_name", skip_serializing)]
    pub(super) old_design_name: Option<String>,
    #[serde(rename = "design_description", skip_serializing)]
    pub(super) old_design_description: Option<String>,
    #[serde(rename = "custom_palette", skip_serializing)]
    pub(super) old_palette: Option<ui::ThemePalette>,
    #[serde(rename = "show_volume_percent", skip_serializing)]
    pub(super) old_show_volume_percent: Option<bool>,

    pub(super) mini_top: bool,
    pub(super) mini_width: f32,
    pub(super) mini_wave: bool,
    pub(super) motion: bool,
    pub(super) show_search: bool,
    pub(super) show_covers: bool,
    pub(super) autoplay: bool,
    pub(super) resume_session: bool,
    pub(super) resume_autoplay: bool,
    pub(super) auto_skip_disliked: bool,
    pub(super) trim_silence: bool,
    pub(super) queue_end: QueueEnd,
    pub(super) ai_action: AiAction,
    pub(super) sessions: HashMap<i64, PlaybackSession>,
    pub(super) lyrics_follow: bool,
    pub(super) lyrics_size: f32,
    pub(super) text: ui::LyricsStyle,
    pub(super) delays: HashMap<String, i64>,
    pub(super) player_height: f32,
    pub(super) padding: f32,
    pub(super) eq: [i8; 10],
    pub(super) eq_on: bool,
    pub(super) stats: Vec<Play>,
    pub(super) track_stats: bool,
    pub(super) censor: bool,
    pub(super) censor_badge: bool,
    pub(super) censor_original: HashSet<String>,
    pub(super) global_keys: bool,
    #[cfg(windows)]
    pub(super) global_bindings: hotkeys::Bindings,
    pub(super) seek_seconds: u8,
    pub(super) volume_percent: u8,
    pub(super) search_history: HashMap<i64, Vec<(bool, String)>>,
    pub(super) undo_actions: bool,
    pub(super) updates: updates::Preferences,
    pub(super) social: HashMap<String, social::Consent>,
    /// The last answer of the site about its owner, so the name does not jump at every start.
    pub(super) site_people: HashMap<String, social::Person>,
    pub(super) copy_separator: String,
    pub(super) export_sections: [bool; 6],
    pub(super) ducking: ducking::Settings,
    pub(super) share: share::Settings,
    pub(super) shortcuts: bool,
    pub(super) cache_size: usize,
    pub(super) show_playlists: bool,
    pub(super) hide_account: bool,
    pub(super) hide_avatar: bool,
    /// Shown instead of the account name, only in this app.
    pub(super) custom_name: String,
    pub(super) hidden_playlists: HashMap<i64, HashSet<(i64, i64)>>,
    pub(super) analytics: analytics::AnalyticsPrefs,
    pub(super) sync_queue: bool,
    pub(super) close_to_tray: bool,
    pub(super) discord: discord::DiscordPrefs,
    pub(super) together: together::TogetherPrefs,
    pub(super) queue_device: String,
    pub(super) sync_pins: bool,
    pub(super) catalog_pins: HashMap<i64, ui::CatalogPins>,
    pub(super) pinned_tracks: HashMap<i64, Vec<TrackDto>>,
    pub(super) pending_queue_playlists: HashMap<i64, HashMap<i64, queue_playlist::PlaylistEntries>>,

    pub(super) volume: f32,
    pub(super) accent: [u8; 3],
    pub(super) width: f32,
    pub(super) folder: String,
    pub(super) history: Vec<(String, String, u64)>,
    pub(super) quality: String,
}
#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default, Debug)]
#[serde(rename_all = "snake_case")]
pub(super) enum QueueEnd {
    Stop,
    Repeat,
    #[default]
    Wave,
}

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default, Debug)]
#[serde(rename_all = "snake_case")]
pub(super) enum AiAction {
    #[default]
    None,
    Skip,
    Dislike,
}

#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct PlaybackSession {
    pub queue: Vec<TrackDto>,
    pub index: usize,
    pub progress: i64,
    pub shuffle: bool,
    pub repeat: u8,
    pub station: String,
    pub wave: Option<String>,
    pub batches: HashMap<String, String>,
    #[serde(default)]
    pub wave_seeds: Vec<String>,
    #[serde(default)]
    pub wave_seen: Vec<String>,
    #[serde(default)]
    pub wave_played: HashSet<String>,
    #[serde(default)]
    pub wave_sessions: HashMap<String, String>,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            appearance_version: 2,
            app_font: 0,
            app_font_file: String::new(),
            theme: ui::DEFAULT_THEME.key.into(),
            local_style: ui::studio::LocalStyle::standard(),
            base_style: ui::studio::LocalStyle::standard(),
            my_themes: vec![],
            scale: 1.,
            old_catalog_volume: None,
            old_catalog_palette: None,
            old_catalog_name: None,
            old_design_name: None,
            old_design_description: None,
            old_palette: None,
            old_show_volume_percent: None,
            mini_top: true,
            mini_width: 396.,
            mini_wave: true,
            motion: true,
            show_search: true,
            show_covers: true,
            autoplay: true,
            resume_session: true,
            resume_autoplay: true,
            auto_skip_disliked: true,
            trim_silence: false,
            queue_end: QueueEnd::Wave,
            ai_action: AiAction::None,
            sessions: HashMap::new(),
            lyrics_follow: true,
            lyrics_size: 36.,
            text: Default::default(),
            delays: Default::default(),
            player_height: 78.,
            padding: CLASSIC_PADDING,
            eq: [0; 10],
            eq_on: false,
            stats: vec![],
            track_stats: true,
            censor: true,
            censor_badge: true,
            censor_original: HashSet::new(),
            global_keys: false,
            #[cfg(windows)]
            global_bindings: hotkeys::defaults(),
            seek_seconds: 5,
            volume_percent: 5,
            search_history: HashMap::new(),
            undo_actions: true,
            updates: Default::default(),
            social: HashMap::new(),
            site_people: HashMap::new(),
            copy_separator: " - ".into(),
            export_sections: [true; 6],
            ducking: Default::default(),
            share: Default::default(),
            shortcuts: true,
            cache_size: 160,
            show_playlists: true,
            hide_account: false,
            hide_avatar: false,
            custom_name: String::new(),
            hidden_playlists: HashMap::new(),
            analytics: Default::default(),
            sync_queue: false,
            close_to_tray: true,
            discord: Default::default(),
            together: Default::default(),
            queue_device: String::new(),
            sync_pins: false,
            catalog_pins: HashMap::new(),
            pinned_tracks: HashMap::new(),
            pending_queue_playlists: HashMap::new(),
            volume: 0.6,
            accent: ui::DEFAULT_THEME.accent,
            width: 230.,
            folder: String::new(),
            history: vec![],
            quality: "lossless".into(),
        }
    }
}
fn lyric_track_key(id: &str) -> &str {
    match id.split_once(':') {
        Some((base, album))
            if !base.is_empty()
                && !album.is_empty()
                && base.bytes().all(|byte| byte.is_ascii_digit())
                && album.bytes().all(|byte| byte.is_ascii_digit()) =>
        {
            base
        }
        _ => id,
    }
}

impl Prefs {
    pub(super) fn seek_step(&self) -> i64 {
        i64::from(self.seek_seconds.clamp(1, 60)) * 1000
    }

    pub(super) fn volume_step(&self) -> f32 {
        f32::from(self.volume_percent.clamp(1, 100)) / 100.
    }

    pub(super) fn playlist_hidden(&self, account: i64, owner: i64, kind: i64) -> bool {
        self.hidden_playlists.get(&account).is_some_and(|ids| ids.contains(&(owner, kind)))
    }

    pub(super) fn set_playlist_hidden(&mut self, account: i64, owner: i64, kind: i64, hidden: bool) {
        if account <= 0 || kind <= 0 { return; }
        if hidden {
            self.hidden_playlists.entry(account).or_default().insert((owner, kind));
        } else if let Some(ids) = self.hidden_playlists.get_mut(&account) {
            ids.remove(&(owner, kind));
            if ids.is_empty() { self.hidden_playlists.remove(&account); }
        }
    }

    pub(super) fn lyric_delay(&self, id: &str) -> i64 {
        let key = lyric_track_key(id);
        self.delays
            .get(key)
            .or_else(|| self.delays.get(id))
            .or_else(|| {
                self.delays
                    .iter()
                    .filter(|(stored, _)| lyric_track_key(stored) == key)
                    .min_by_key(|(stored, _)| *stored)
                    .map(|(_, delay)| delay)
            })
            .copied()
            .unwrap_or_default()
    }

    pub(super) fn set_lyric_delay(&mut self, id: &str, delay: i64) {
        let key = lyric_track_key(id);
        self.delays
            .retain(|stored, _| lyric_track_key(stored) != key);
        if delay != 0 {
            self.delays.insert(key.into(), delay.clamp(-30_000, 30_000));
        }
    }

    pub(super) fn restore_classic_defaults(&mut self) {
        if self.appearance_version != 0 {
            return;
        }
        if self.accent == [255, 181, 158] && self.padding == 32. && self.width == 230. {
            self.accent = CLASSIC_ACCENT;
            self.padding = CLASSIC_PADDING;
        }
        self.appearance_version = 1;
    }
}
pub(super) fn prefs_path() -> Option<std::path::PathBuf> {
    std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(|v| {
            std::path::PathBuf::from(v)
                .join(".mashiro")
                .join("native.json")
        })
}

pub(super) fn replace_file(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let dir = path.parent().ok_or("Не найдена папка настроек mashiro")?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    file.write_all(bytes).map_err(|e| e.to_string())?;
    file.persist(path).map_err(|e| e.error.to_string())?;
    Ok(())
}

/// One unreadable field, for example from another version, must not reset all the others.
fn parse(bytes: &[u8]) -> Option<Prefs> {
    if let Ok(prefs) = serde_json::from_slice(bytes) {
        return Some(prefs);
    }
    let saved: serde_json::Map<String, serde_json::Value> = serde_json::from_slice(bytes).ok()?;
    let readable: serde_json::Map<_, _> = saved
        .into_iter()
        .filter(|(key, value)| {
            serde_json::from_value::<Prefs>(serde_json::json!({ key: value })).is_ok()
        })
        .collect();
    serde_json::from_value(readable.into()).ok()
}

pub(super) fn load() -> Prefs {
    let Some(path) = prefs_path() else {
        return Prefs::fresh();
    };
    let Ok(bytes) = std::fs::read(&path) else {
        return Prefs::fresh();
    };
    if serde_json::from_slice::<Prefs>(&bytes).is_err() {
        let _ = std::fs::copy(&path, path.with_file_name("native.broken.json"));
    }
    let mut prefs = parse(&bytes).unwrap_or_else(Prefs::fresh);
    prefs.text.migrate_typography();
    prefs
}

#[test]
fn one_unreadable_field_keeps_the_rest() {
    let prefs = parse(br#"{"updates":{"automatic":true},"queue_end":"from the future","volume":0.25}"#).unwrap();
    assert_eq!(prefs.updates.automatic, Some(true));
    assert_eq!(prefs.volume, 0.25);
    assert_eq!(prefs.queue_end, QueueEnd::Wave);
    assert!(parse(b"{").is_none());
}

impl App {
    pub(super) fn save_prefs(&self) {
        let result = self.prefs_file().map(|(path, bytes)| {
            crate::disk::later(move || {
                if let Err(error) = replace_file(&path, &bytes) {
                    eprintln!("Не удалось сохранить настройки: {error}");
                }
            })
        });
        if let Err(error) = result {
            eprintln!("Не удалось сохранить настройки: {error}");
        }
    }
    /// For the places that must know the settings are really saved.
    pub(super) fn try_save_prefs(&self) -> Result<(), String> {
        let (path, bytes) = self.prefs_file()?;
        crate::disk::flush();
        replace_file(&path, &bytes)
    }
    fn prefs_file(&self) -> Result<(std::path::PathBuf, Vec<u8>), String> {
        let path = prefs_path().ok_or("Не найдена папка настроек mashiro")?;
        let bytes = serde_json::to_vec(&self.prefs).map_err(|e| e.to_string())?;
        let choices = choices::Choices::of(&self.prefs);
        if *self.choices.borrow() != choices {
            choices.save()?;
            self.choices.replace(choices);
        }
        Ok((path, bytes))
    }
}

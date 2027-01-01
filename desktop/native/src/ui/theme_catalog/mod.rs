//! Themes published on the website: browsing, installing and sharing.
use super::*;
mod install;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use crate::web_login::site_origin;
use install::Install;
use studio::{LocalStyle, OwnTheme, VolumeDisplay};

/// Catalog theme that new users start with.
const DEFAULT_ENTRY: &str = "bubble";

#[derive(Clone, serde::Deserialize)]
struct Entry {
    id: String,
    name: String,
    description: String,
    author: Option<String>,
    #[serde(rename = "authorKey")]
    author_key: Option<String>,
    accent: Option<[u8; 3]>,
    #[serde(rename = "volumeDisplay")]
    volume_display: Option<VolumeDisplay>,
    #[serde(rename = "playerHeight")]
    player_height: Option<u8>,
    design: Option<studio::Design>,
    #[serde(rename = "bundleHash")]
    bundle_hash: Option<String>,
    #[serde(skip)]
    assets: Option<LocalStyle>,
    palette: ThemePalette,
}
impl Entry {
    fn author(&self) -> &str {
        match (self.author_key.as_deref(), self.author.as_deref()) {
            (_, None) | (None, Some("aeviww")) => "aevi",
            (_, Some(author)) => author,
        }
    }

    fn installed(&self, prefs: &Prefs) -> Option<String> {
        // A catalog design may share its palette with a built-in colour preset.
        if self.design.is_some() || self.bundle_hash.is_some() {
            return prefs.my_themes.iter().find(|t| t.source == self.id).map(OwnTheme::key);
        }
        prefs.installed(&self.id)
    }

    fn upgrade_layout(&self, style: &mut LocalStyle) -> bool {
        let Some(design) = &self.design else { return false };
        // The first catalog client ignored height. Its successor only copied height.
        let mut legacy = LocalStyle::standard();
        if style.design.layout.player.height.is_some() {
            legacy.design.layout.player.height = self.player_height;
        }
        if *style == legacy && style.design != *design {
            style.design = design.clone();
            return true;
        }
        false
    }

    /// Selects the local copy, or makes one first. The theme keeps working offline.
    fn apply(&self, prefs: &mut Prefs) {
        if let Some(key) = self.installed(prefs) {
            prefs.select_theme(&key);
            if self.upgrade_layout(&mut prefs.local_style) {
                prefs.store_theme();
            }
            return;
        }
        let mut style = self.assets.clone().unwrap_or_else(LocalStyle::standard);
        if studio::media::bundled(&self.id).is_some() {
            style.wallpaper = self.id.clone();
        }
        if let Some(design) = &self.design {
            style.design = design.clone();
        } else {
            style.design.layout.player.height = self.player_height;
        }
        if let Some(mode) = self.volume_display {
            style.design.layout.player.volume.set_mode(mode);
        }
        prefs.add_theme(OwnTheme {
            name: self.name.clone(),
            description: self.description.clone(),
            source: self.id.clone(),
            palette: self.palette,
            accent: self.accent.unwrap_or(prefs.accent),
            style,
            ..Default::default()
        });
    }
    fn matches(&self, query: &str) -> bool {
        let author = self.author();
        format!("{} {author} {}", self.name, self.description).to_lowercase().contains(query)
    }
}

impl Prefs {
    /// Settings for the first launch. `default()` also fills the gaps in saved files,
    /// so it must not add a theme there.
    pub(crate) fn fresh() -> Self {
        let mut prefs = Self::default();
        prefs.select_default_theme();
        prefs
    }

    pub(crate) fn select_default_theme(&mut self) {
        if let Some(entry) = collection().iter().find(|e| e.id == DEFAULT_ENTRY) {
            entry.apply(self);
        }
    }

    pub(crate) fn upgrade_catalog_layouts(&mut self) {
        if self.my_themes.is_empty() {
            return;
        }
        let entries = collection();
        for theme in &mut self.my_themes {
            let Some(entry) = entries.iter().find(|e| e.id == theme.source) else { continue };
            let active = theme.key() == self.theme;
            if active && self.local_style != theme.style {
                continue;
            }
            let old_bubble = theme.source == "bubble" && theme.name == "Bubble";
            if old_bubble || (theme.source == "mocha" && theme.name == "Mocha") {
                theme.name.clone_from(&entry.name);
            }
            let upgraded = entry.upgrade_layout(&mut theme.style);
            if old_bubble {
                let layout = &mut theme.style.design.layout;
                layout.sidebar.mode = studio::layout::Mode::Icons;
                layout.player.volume.read_only_percent = true;
                layout.player.volume.set_mode(VolumeDisplay::Both);
            }
            if (upgraded || old_bubble) && active {
                self.local_style = theme.style.clone();
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct ThemeCatalog {
    install: Option<Install>,
    entries: Vec<Entry>,
    loading: bool,
    error: Option<String>,
    loaded: bool,
    query: String,
}

fn screenshot(id: &str) -> Option<&'static [u8]> {
    macro_rules! images {
        ($($key:literal),+ $(,)?) => {
            match id {
                $($key => Some(include_bytes!(concat!("previews/", $key, ".webp")))),+,
                _ => None,
            }
        };
    }
    images!(
        "snow", "orbit", "rain", "petals", "fireflies",
        "spotify", "music", "cloud", "mono", "bubble",
        "wave", "tokyo-mix", "dracula-mix", "nord-mix", "mocha",
        "latte-mix", "matcha", "sand-mix", "blush", "pool",
        "ink", "cherry", "plasma", "lagoon", "acid",
        "tape", "terminal", "dusk", "steel", "sakura",
        "tide", "iris", "amber", "glacier", "sage",
    )
}

pub(super) fn preview_texture(ctx: &Context, id: &str) -> Option<TextureId> {
    let bytes = screenshot(id)?;
    let key = Id::new(("catalog-preview", id));
    if let Some(texture) = ctx.data(|d| d.get_temp::<TextureHandle>(key)) {
        return Some(texture.id());
    }
    let image = pixels(image::load_from_memory(bytes).ok()?);
    let texture = ctx.load_texture(id, image, TextureOptions::LINEAR);
    let texture_id = texture.id();
    ctx.data_mut(|d| d.insert_temp(key, texture));
    Some(texture_id)
}

fn collection() -> Vec<Entry> {
    decode_entries(include_bytes!("collection.json")).expect("invalid bundled theme catalog")
}

async fn fetch() -> Result<Vec<Entry>, String> {
    let client = crate::network::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
        .map_err(|e| e.to_string())?;
    let mut response = client
        .get(format!("{}/api/v1/themes", site_origin()))
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|_| "Сайт с темами не отвечает. Проверь подключение к интернету.")?;
    if response.status().as_u16() == 403
        || response
            .headers()
            .get("content-type")
            .is_some_and(|v| v.as_bytes().starts_with(b"text/html"))
    {
        return Err("Сайт ограничил доступ к каталогу тем.".into());
    }
    if !response.status().is_success() {
        return Err(format!("Сайт ответил ошибкой {}.", response.status().as_u16()));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        if bytes.len() + chunk.len() > 4 * 1024 * 1024 {
            return Err("Слишком большой каталог.".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    decode_entries(&bytes)
}

fn decode_entries(bytes: &[u8]) -> Result<Vec<Entry>, String> {
    let mut entries: Vec<Entry> =
        serde_json::from_slice(bytes).map_err(|_| "Каталог пришёл в неизвестном формате.")?;
    for entry in &mut entries {
        if entry.id == "bubble" && entry.author_key.is_none() {
            entry.name = "Фуксия".into();
            entry.volume_display = Some(VolumeDisplay::Both);
            if let Some(design) = &mut entry.design {
                design.layout.sidebar.mode = studio::layout::Mode::Icons;
                design.layout.sidebar.gear = false;
                design.layout.player.height = design.layout.player.height.or(entry.player_height);
                design.layout.player.volume.read_only_percent = true;
                design.layout.player.volume.set_mode(VolumeDisplay::Both);
            }
        }
    }
    if entries.iter().any(|entry| {
        !crate::theme_link::valid(&entry.id)
            || entry.design.as_ref().is_some_and(|d| d.validate().is_err())
            || entry.player_height.is_some_and(|h| !(60..=140).contains(&h))
    }) {
        return Err("Каталог пришёл в неизвестном формате.".into());
    }
    Ok(entries)
}

// Only the random reference goes into the URL. The draft stays on this device.
type Draft = (String, std::time::Instant, Vec<u8>);
static DRAFT: std::sync::Mutex<Option<Draft>> = std::sync::Mutex::new(None);

pub(crate) fn take_draft(token: &[u8]) -> Option<Vec<u8>> {
    let mut guard = DRAFT.lock().ok()?;
    let (ticket, created, _) = guard.as_ref()?;
    if created.elapsed() > Duration::from_secs(180) {
        *guard = None;
        return None;
    }
    if token != ticket.as_bytes() { return None; }
    guard.take().map(|(_, _, data)| data)
}

pub(super) fn publish_url(p: &Prefs) -> Result<String, String> {
    if let Some(name) = p.repeats() {
        return Err(format!("«{name}» уже есть в каталоге. Опубликовать можно только свою тему: поменяй цвета или акцент."));
    }
    let data = studio::files::draft(p)?;
    let token = URL_SAFE_NO_PAD.encode(rand::random::<[u8; 32]>());
    *DRAFT.lock().map_err(|e| e.to_string())? = Some((token.clone(), std::time::Instant::now(), data));
    Ok(format!("{}/theme/create#draft={token}", site_origin()))
}

impl App {
    fn load_theme_catalog(&mut self) {
        if self.theme_catalog.entries.is_empty() {
            self.theme_catalog.entries = collection();
        }
        self.theme_catalog.loading = true;
        self.task(fetch(), |app, result| {
            let catalog = &mut app.theme_catalog;
            catalog.loading = false;
            match result {
                Ok(mut entries) => {
                    // Older servers can still supply community themes alongside the bundled ones.
                    for local in collection() {
                        if let Some(remote) = entries.iter_mut().find(|e| e.id == local.id) {
                            if remote.design.is_none() {
                                *remote = local;
                            }
                        } else {
                            entries.push(local);
                        }
                    }
                    catalog.entries = entries;
                    catalog.loaded = true;
                    catalog.error = None;
                }
                Err(error) => catalog.error = Some(error),
            }
        });
    }

    pub(super) fn catalog_tab(&mut self, ui: &mut Ui) {
        let c = &self.theme_catalog;
        if !c.loaded && !c.loading && c.error.is_none() {
            self.load_theme_catalog();
        }
        let c = &mut self.theme_catalog;
        let (mut reload, mut open) = (false, false);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8., 8.);
            field(ui, &mut c.query, "\u{e001}   Тема или автор", 240., false);
            ui.add_enabled_ui(!c.loading, |ui| {
                reload = pill(ui, if c.loading { "Обновляем…" } else { "Обновить" }, false);
            });
            open = pill(ui, "Открыть сайт", false);
        });
        ui.add_space(12.);
        if let Some(error) = &c.error {
            error_text(ui, error);
            if !c.entries.is_empty() {
                note(ui, "Показаны доступные на устройстве темы.");
            }
            ui.add_space(8.);
        }
        let query = c.query.trim().to_lowercase();
        let shown: Vec<_> = c.entries.iter().filter(|e| e.matches(&query)).collect();
        let mut clicked = None;
        if c.loading && c.entries.is_empty() {
            ui.horizontal(|ui| {
                ui.spinner();
                note(ui, "Загружаем темы…");
            });
        } else if shown.is_empty() && c.loaded {
            note(ui, if c.entries.is_empty() {
                "В каталоге пока нет тем. Опубликуй первую из вкладки «Темы»."
            } else {
                "Ничего не нашлось. Попробуй другое название или автора."
            });
        } else {
            let cards: Vec<_> = shown
                .iter()
                .map(|e| {
                    (e.id.as_str(), e.name.as_str(), e.palette, e.accent.unwrap_or(self.prefs.accent))
                })
                .collect();
            let current = shown
                .iter()
                .find(|e| e.installed(&self.prefs).as_ref() == Some(&self.prefs.theme))
                .map_or("", |e| e.id.as_str());
            clicked = studio::theme_grid(ui, &cards, current, true)
                .and_then(|id| shown.iter().find(|e| e.id == id))
                .map(|e| (*e).clone());
        }
        if let Some(entry) = clicked {
            self.theme_catalog.install = Some(Install::Ready(entry));
        }
        if reload {
            self.load_theme_catalog();
        }
        if open {
            let _ = webbrowser::open(&format!("{}/theme", site_origin()));
        }
    }
}

#[test]
fn installed_theme_is_kept_once_and_brings_its_accent() {
    let entries = decode_entries(
        br##"[{"id":"night-sea","name":"Night","description":"Test","author":"Me","authorKey":"x",
        "accent":[1,2,3],"playerHeight":60,"volumeDisplay":"percent",
        "palette":{"background":[9,9,9],"surface":[1,1,1],"raised":[2,2,2],"hover":[3,3,3],"text":[250,250,250]}},
        {"id":"sakura","name":"Sakura","description":"Test",
        "palette":{"background":[9,9,9],"surface":[1,1,1],"raised":[2,2,2],"hover":[3,3,3],"text":[250,250,250]}}]"##,
    )
    .unwrap();
    let mut p = Prefs::default();
    for _ in 0..2 {
        p.select_theme("nord");
        entries[0].apply(&mut p);
        assert_eq!((p.my_themes.len(), p.accent), (1, [1, 2, 3]));
        assert_eq!(p.design().layout.player.height, Some(60));
        assert_eq!(p.palette().background, [9; 3]);
        assert!(p.design().layout.player.volume.mode() == VolumeDisplay::Percent);
    }
    // A downloaded theme is not the user's, and neither is its renamed copy.
    assert!(publish_url(&p).is_err());
    p.copy_theme();
    assert!(publish_url(&p).is_err());
    p.accent = [3, 2, 1];
    assert!(publish_url(&p).is_ok());
    // Themes the app already ships are not duplicated.
    entries[1].apply(&mut p);
    assert_eq!((p.theme.as_str(), p.my_themes.len()), ("sakura", 2));
    assert!(entries[0].matches("me") && entries[1].matches("aevi"));
    assert!(decode_entries(b"<html>").is_err());
}

#[test]
fn publish_link_only_carries_a_single_use_reference() {
    let mut p = Prefs::default();
    p.local_style.design.layout.player.height = Some(60);
    p.local_style.wallpaper = "snow".into();
    p.accent = [1, 2, 3];
    let url = publish_url(&p).unwrap();
    let (_, token) = url.split_once("#draft=").unwrap();
    assert_eq!(token.len(), 43);
    assert!(take_draft(b"wrong").is_none());
    let data: serde_json::Value = serde_json::from_slice(&take_draft(token.as_bytes()).unwrap()).unwrap();
    assert!(take_draft(token.as_bytes()).is_none());
    assert_eq!(data["design"]["layout"]["player"]["height"], 60);
    assert!(data["images"]["wallpaper"].as_str().unwrap().starts_with("UklGR"));
}

#[test]
fn collection_preserves_custom_sizes_and_colours() {
    let mut prefs = Prefs::default();
    for entry in collection() {
        assert!(screenshot(&entry.id).is_some());
        entry.apply(&mut prefs);
        assert!(entry.design.as_ref() == Some(prefs.design()));
        assert_eq!(prefs.palette(), entry.palette);
        if let Some(height) = entry.player_height {
            assert_eq!(prefs.design().layout.player.height, Some(height));
            assert_eq!(Some(prefs.accent), entry.accent);
        }
    }
}

#[test]
fn new_users_start_with_fuchsia_and_saved_themes_stay() {
    let mut prefs = Prefs::fresh();
    assert_eq!((prefs.theme_title(), prefs.accent), ("Фуксия", [255, 0, 122]));
    assert!(!prefs.design().layout.sidebar.gear);
    prefs.select_theme("nord");
    prefs.select_default_theme();
    assert_eq!((prefs.theme_title(), prefs.my_themes.len()), ("Фуксия", 1));
    let saved: Prefs = serde_json::from_str(r#"{"appearance_version":2,"theme":"nord"}"#).unwrap();
    assert!(saved.theme == "nord" && saved.my_themes.is_empty());
}

#[test]
fn upgrade_only_untouched_catalog_layouts() {
    let mut entry = collection().into_iter().find(|e| e.id == "cloud").unwrap();
    let design = entry.design.take().unwrap();
    let mut prefs = Prefs::default();
    entry.volume_display = None;
    entry.apply(&mut prefs);
    entry.design = Some(design.clone());
    entry.apply(&mut prefs);
    assert!(prefs.design() == &design);
    prefs.local_style.design.layout.player.height = Some(93);
    entry.apply(&mut prefs);
    assert_eq!(prefs.design().layout.player.height, Some(93));
    assert_eq!(prefs.my_themes.len(), 1);
}

#[test]
fn startup_upgrades_pre_height_music_and_inactive_copies_without_changing_selection() {
    let mut prefs = Prefs::default();
    for source in ["cloud", "mono", "music"] {
        let mut style = LocalStyle::standard();
        if source == "mono" {
            style.design.layout.sidebar.width = 278;
        }
        prefs.add_theme(OwnTheme { source: source.into(), style, ..Default::default() });
    }
    let key = prefs.theme.clone();
    prefs.upgrade_catalog_layouts();
    let player = &prefs.design().layout.player;
    assert!(player.top && player.panel.inset == 0 && player.height == Some(68));
    assert!(player.volume.mode() == VolumeDisplay::Slider);
    assert!(prefs.own_theme().unwrap().style == prefs.local_style);
    assert_eq!(prefs.theme, key);
    assert_eq!(prefs.my_themes[1].style.design.layout.sidebar.width, 278);
    assert!(prefs.my_themes[0].style.design.layout.sidebar.mode == studio::layout::Mode::Icons);
    let themes = prefs.my_themes.clone();
    prefs.upgrade_catalog_layouts();
    assert!(prefs.my_themes == themes);
}

#[test]
fn old_bubble_gains_compact_navigation_and_plain_percent_once() {
    let mut prefs = Prefs::default();
    let mut style = LocalStyle::standard();
    style.design.layout.player.height = Some(88);
    prefs.add_theme(OwnTheme {
        source: "bubble".into(),
        name: "Bubble".into(),
        style,
        ..Default::default()
    });
    prefs.upgrade_catalog_layouts();
    assert_eq!(prefs.own_theme().unwrap().name, "Фуксия");
    assert!(prefs.design().layout.sidebar.mode == studio::layout::Mode::Icons);
    assert_eq!(prefs.design().layout.player.height, Some(88));
    let volume = &mut prefs.local_style.design.layout.player.volume;
    assert!(volume.mode() == VolumeDisplay::Both && volume.read_only_percent);
    volume.read_only_percent = false;
    prefs.store_theme();
    prefs.upgrade_catalog_layouts();
    assert!(!prefs.design().layout.player.volume.read_only_percent);
}

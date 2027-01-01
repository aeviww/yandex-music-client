//! Which theme is active, the user's own themes, and what belongs to each.
use super::*;
use layout::VolumeDisplay;
use serde::{Deserialize, Serialize};

const OWN: &str = "my-";
const NAME: &str = "Моя тема";

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct OwnTheme {
    pub id: u32,
    pub name: String,
    pub description: String,
    /// Catalog id for themes installed from the website.
    pub source: String,
    /// Colours and pictures at the moment of installation: unchanged, the theme is not the user's.
    pub published: String,
    pub palette: ThemePalette,
    /// Panel shades follow the background and text.
    pub auto_shades: bool,
    pub accent: [u8; 3],
    pub style: LocalStyle,
}
impl OwnTheme {
    pub fn key(&self) -> String {
        format!("{OWN}{}", self.id)
    }
}

impl LocalStyle {
    /// The look every built-in theme starts from.
    pub(crate) fn standard() -> Self {
        let mut style = Self::default();
        let d = &mut style.design;
        d.knob_size = 10;
        d.corners.windows = 16;
        d.corners.play = 19;
        d.corners.cards = 12;
        let player = &mut d.layout.player;
        player.panel.inset = 8;
        player.panel.radius = 16;
        player.timeline_span = layout::TimelineSpan::Center;
        player.volume.knob_size = 10;
        player.volume.set_mode(VolumeDisplay::Both);
        style
    }
}

/// What makes a theme recognizable: the server compares the same things.
fn looks(palette: &ThemePalette, accent: [u8; 3], style: &LocalStyle) -> String {
    use sha2::{Digest, Sha256};
    let pictures = [&style.wallpaper, &style.play, &style.knob, &style.logo, &style.search, &style.volume];
    let data = serde_json::to_vec(&(palette, accent, pictures)).unwrap_or_default();
    hex::encode(Sha256::digest(data))
}

impl Prefs {
    /// Name of the published theme that the current look repeats.
    pub(crate) fn repeats(&self) -> Option<&str> {
        let palette = self.palette();
        if let Some(theme) = theme::THEMES.iter().find(|t| t.palette == palette && t.accent == self.accent) {
            return Some(theme.title);
        }
        let own = self.own_theme()?;
        (!own.published.is_empty() && own.published == looks(&palette, self.accent, &self.local_style)).then_some(own.name.as_str())
    }

    pub(crate) fn own_theme(&self) -> Option<&OwnTheme> {
        let id = self.theme.strip_prefix(OWN)?.parse::<u32>().ok()?;
        self.my_themes.iter().find(|theme| theme.id == id)
    }
    pub(crate) fn own_theme_mut(&mut self) -> Option<&mut OwnTheme> {
        let id = self.theme.strip_prefix(OWN)?.parse::<u32>().ok()?;
        self.my_themes.iter_mut().find(|theme| theme.id == id)
    }
    pub(crate) fn palette(&self) -> ThemePalette {
        self.own_theme()
            .map(|theme| theme.palette)
            .or_else(|| theme::builtin(&self.theme).map(|theme| theme.palette))
            .unwrap_or_default()
    }
    pub(crate) fn theme_title(&self) -> &str {
        self.own_theme()
            .map(|theme| theme.name.as_str())
            .or_else(|| theme::builtin(&self.theme).map(|theme| theme.title))
            .unwrap_or(theme::DEFAULT_THEME.title)
    }
    /// Copies the live accent and layout back to where they are kept.
    pub(crate) fn store_theme(&mut self) {
        let (accent, style) = (self.accent, self.local_style.clone());
        if let Some(own) = self.own_theme_mut() {
            own.accent = accent;
            own.style = style;
        } else {
            self.base_style = style;
        }
    }
    pub(crate) fn select_theme(&mut self, key: &str) {
        self.store_theme();
        let was_own = self.own_theme().is_some();
        self.theme = key.into();
        if let Some(own) = self.own_theme() {
            (self.accent, self.local_style) = (own.accent, own.style.clone());
            return;
        }
        let theme = theme::builtin(key).unwrap_or(theme::DEFAULT_THEME);
        self.theme = theme.key.into();
        self.accent = theme.accent;
        if was_own {
            self.local_style = self.base_style.clone();
        }
    }
    pub(crate) fn add_theme(&mut self, mut theme: OwnTheme) {
        theme.id = self
            .my_themes
            .iter()
            .map(|theme| theme.id)
            .max()
            .unwrap_or(0)
            + 1;
        let name = match theme.name.trim() {
            "" => NAME.to_owned(),
            name => name.to_owned(),
        };
        let taken = |name: &str| self.my_themes.iter().any(|theme| theme.name == name);
        theme.name = (1..)
            .map(|n| {
                if n == 1 {
                    name.clone()
                } else {
                    format!("{name} {n}")
                }
            })
            .find(|name| !taken(name))
            .unwrap_or(name.clone());
        if !theme.source.is_empty() {
            theme.published = looks(&theme.palette, theme.accent, &theme.style);
        }
        let key = theme.key();
        self.my_themes.push(theme);
        self.select_theme(&key);
    }
    /// Copies the current look into a theme of the user's own.
    pub(crate) fn copy_theme(&mut self) {
        self.store_theme();
        let theme = match self.own_theme() {
            Some(own) => OwnTheme {
                source: String::new(),
                ..own.clone()
            },
            None => OwnTheme {
                name: NAME.into(),
                palette: self.palette(),
                accent: self.accent,
                style: self.local_style.clone(),
                ..Default::default()
            },
        };
        self.add_theme(theme);
    }
    /// Key of the local theme that came from this catalog entry.
    pub(crate) fn installed(&self, id: &str) -> Option<String> {
        theme::builtin(id)
            .map(|theme| theme.key.into())
            .or_else(|| {
                self.my_themes
                    .iter()
                    .find(|theme| theme.source == id)
                    .map(OwnTheme::key)
            })
    }
    pub(crate) fn delete_theme(&mut self, key: &str) {
        if self.theme == key {
            self.select_theme(theme::DEFAULT_THEME.key);
        }
        self.my_themes.retain(|theme| theme.key() != key);
    }
    /// Colours of built-in themes never change: the first edit makes a copy.
    pub(crate) fn set_palette(&mut self, palette: ThemePalette) {
        if self.own_theme().is_none() {
            self.copy_theme();
        }
        if let Some(own) = self.own_theme_mut() {
            own.palette = palette;
        }
    }

    /// Moves settings written before own themes existed. Nobody loses a theme.
    pub(crate) fn migrate_themes(&mut self) {
        if self.appearance_version >= 2 {
            return;
        }
        self.appearance_version = 2;
        let old_style = std::mem::take(&mut self.local_style);
        let old_theme = std::mem::take(&mut self.theme);
        let accent = self.accent;
        self.base_style = LocalStyle::standard();
        if self.old_show_volume_percent == Some(false) {
            self.base_style
                .design
                .layout
                .player
                .volume
                .set_mode(VolumeDisplay::Slider);
        }
        self.local_style = self.base_style.clone();
        self.theme = theme::DEFAULT_THEME.key.into();

        let palette = self.old_palette.take();
        let touched = old_style != LocalStyle::default() && old_style != LocalStyle::standard();
        if old_theme == "custom" || touched || palette.is_some_and(|p| p != OLD_PALETTE) {
            let mut style = old_style;
            let volume = &mut style.design.layout.player.volume;
            volume.set_mode(volume.mode());
            let theme = OwnTheme {
                name: self.old_design_name.take().unwrap_or_default(),
                description: self.old_design_description.take().unwrap_or_default(),
                palette: palette.unwrap_or(OLD_PALETTE),
                accent,
                style,
                ..Default::default()
            };
            self.add_theme(theme);
        }
        match old_theme.as_str() {
            "custom" => return,
            "oled" if accent == [255, 40, 133] => self.select_theme(theme::DEFAULT_THEME.key),
            key if theme::builtin(key).is_some() => {
                self.select_theme(key);
                self.accent = accent;
            }
            key => match key.strip_prefix("catalog:") {
                Some(id) if theme::builtin(id).is_some() => {
                    self.select_theme(id);
                    self.accent = accent;
                }
                Some(id) => {
                    let mut style = LocalStyle::standard();
                    if let Some(mode) = self.old_catalog_volume.take() {
                        style.design.layout.player.volume.set_mode(mode);
                    }
                    let theme = OwnTheme {
                        name: self.old_catalog_name.take().unwrap_or_default(),
                        source: id.into(),
                        palette: self.old_catalog_palette.take().unwrap_or(OLD_PALETTE),
                        accent,
                        style,
                        ..Default::default()
                    };
                    self.add_theme(theme);
                }
                None => self.select_theme(theme::DEFAULT_THEME.key),
            },
        }
    }
}
/// What `custom_palette` held until somebody edited it.
const OLD_PALETTE: ThemePalette = ThemePalette {
    background: [0; 3],
    surface: [9; 3],
    raised: [18; 3],
    hover: [27; 3],
    text: [255; 3],
};

#[cfg(test)]
mod tests {
    use super::*;

    fn migrated(json: serde_json::Value) -> Prefs {
        let mut p: Prefs = serde_json::from_value(json).unwrap();
        p.migrate_themes();
        let again = serde_json::to_string(&p).unwrap();
        let mut p: Prefs = serde_json::from_str(&again).unwrap();
        p.migrate_themes();
        assert_eq!(
            serde_json::to_string(&p).unwrap(),
            again,
            "migration runs once"
        );
        p
    }
    fn old(theme: &str, accent: [u8; 3]) -> serde_json::Value {
        serde_json::json!({"appearance_version": 1, "theme": theme, "accent": accent,
            "custom_palette": OLD_PALETTE, "design_name": "Моя тема",
            "local_style": LocalStyle::default()})
    }

    #[test]
    fn untouched_settings_get_the_new_default() {
        for p in [migrated(old("oled", [255, 40, 133])), Prefs::default()] {
            assert_eq!(
                (p.theme.as_str(), p.accent),
                ("mashiro", theme::DEFAULT_THEME.accent)
            );
            assert!(p.my_themes.is_empty() && p.local_style == LocalStyle::standard());
        }
    }
    #[test]
    fn chosen_theme_and_accent_survive() {
        let p = migrated(old("nord", [1, 200, 3]));
        assert_eq!((p.theme.as_str(), p.accent), ("nord", [1, 200, 3]));
        let mut json = old("oled", [255, 40, 133]);
        json["show_volume_percent"] = false.into();
        let p = migrated(json);
        assert!(p.local_style.design.layout.player.volume.mode() == VolumeDisplay::Slider);
    }
    #[test]
    fn custom_theme_moves_to_own_themes() {
        for active in ["custom", "forest"] {
            let mut json = old(active, [9, 90, 200]);
            json["custom_palette"]["surface"] = serde_json::json!([12, 19, 44]);
            json["design_name"] = "Сумерки".into();
            json["local_style"]["design"]["shape"] = "arc".into();
            json["local_style"]["design"]["layout"]["player"]["volume"]["percent"] = true.into();
            let p = migrated(json);
            assert_eq!(p.my_themes.len(), 1);
            let own = &p.my_themes[0];
            assert_eq!((own.name.as_str(), own.accent), ("Сумерки", [9, 90, 200]));
            assert_eq!(own.palette.surface, [12, 19, 44]);
            assert!(own.style.design.shape == Shape::Arc);
            assert!(own.style.design.layout.player.volume.mode() == VolumeDisplay::Percent);
            assert_eq!(p.own_theme().is_some(), active == "custom");
            assert_eq!(p.local_style == LocalStyle::standard(), active != "custom");
        }
    }
    #[test]
    fn catalog_themes_become_local() {
        let p = migrated(old("catalog:sakura", [1, 2, 3]));
        assert_eq!(p.theme, "sakura");
        let mut json = old("catalog:somebody", [1, 200, 3]);
        json["catalog_name"] = "Чужая".into();
        json["catalog_palette"] = serde_json::json!({"background": [4, 5, 6]});
        let p = migrated(json);
        assert_eq!(
            (p.theme_title(), p.palette().background),
            ("Чужая", [4, 5, 6])
        );
    }
    #[test]
    fn editing_a_builtin_theme_makes_a_copy() {
        let mut p = Prefs::default();
        p.local_style.design.shape = Shape::Wave;
        p.select_theme("nord");
        assert!(
            p.local_style.design.shape == Shape::Wave,
            "layout stays between built-in themes"
        );
        let mut palette = p.palette();
        palette.background = [1, 2, 3];
        p.set_palette(palette);
        assert_eq!((p.my_themes.len(), p.palette().background), (1, [1, 2, 3]));
        p.accent = [7; 3];
        p.local_style.design.shape = Shape::Arc;
        let own = p.theme.clone();
        p.select_theme("mashiro");
        assert!(p.local_style.design.shape == Shape::Wave && p.accent != [7; 3]);
        p.select_theme(&own);
        assert!(p.local_style.design.shape == Shape::Arc && p.accent == [7; 3]);
        p.copy_theme();
        assert_eq!(p.theme_title(), "Моя тема 2");
        let copy = p.theme.clone();
        p.delete_theme(&copy);
        assert_eq!((p.theme.as_str(), p.my_themes.len()), ("mashiro", 1));
        p.select_theme("missing");
        assert_eq!(p.theme, "mashiro");
    }
}

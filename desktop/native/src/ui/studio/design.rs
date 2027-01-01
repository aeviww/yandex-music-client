use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    #[default]
    Line,
    Arc,
    Wave,
    Spectrum,
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Corners {
    pub buttons: u8,
    pub cards: u8,
    pub covers: u8,
    pub fields: u8,
    pub windows: u8,
    pub play: u8,
    pub rows: u8,
}
impl Default for Corners {
    fn default() -> Self {
        Self {
            buttons: 8,
            cards: 10,
            covers: 9,
            fields: 8,
            windows: 12,
            play: 16,
            rows: 8,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Design {
    pub effects: super::effects::Effects,
    pub layout: super::layout::LayoutSpec,
    pub round: bool,
    pub corners: Corners,
    pub shape: Shape,
    pub thickness: u8,
    pub amplitude: u8,
    pub waves: u8,
    pub knob_size: u8,
    pub wallpaper_opacity: u8,
    pub show_play_icon: bool,
    pub spectrum_backdrop: bool,
    pub rail: Option<[u8; 3]>,
    pub progress: Option<[u8; 3]>,
    pub player: Option<[u8; 3]>,
    pub sidebar: Option<[u8; 3]>,
}
impl Default for Design {
    fn default() -> Self {
        Self {
            effects: Default::default(),
            layout: Default::default(),
            round: true,
            corners: Default::default(),
            shape: Shape::Line,
            thickness: 4,
            amplitude: 5,
            waves: 4,
            knob_size: 14,
            wallpaper_opacity: 40,
            show_play_icon: true,
            spectrum_backdrop: true,
            rail: None,
            progress: None,
            player: None,
            sidebar: None,
        }
    }
}
impl Design {
    pub fn validate(&self) -> Result<(), String> {
        let c = self.corners;
        if !self.layout.valid() || !self.effects.valid()
            || [
                c.buttons, c.cards, c.covers, c.fields, c.windows, c.play, c.rows,
            ]
            .into_iter()
            .any(|n| n > 40)
            || !(1..=8).contains(&self.thickness)
            || self.amplitude > 7
            || !(1..=12).contains(&self.waves)
            || self.knob_size > 24
            || self.wallpaper_opacity > 100
        {
            return Err("Параметры темы выходят за допустимые пределы".into());
        }
        Ok(())
    }
}

#[derive(Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct LocalStyle {
    pub design: Design,
    pub wallpaper: String,
    pub play: String,
    pub knob: String,
    pub logo: String,
    pub search: String,
    pub volume: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_themes_keep_their_controls() {
        let d: Design = serde_json::from_str(r#"{"shape":"arc"}"#).unwrap();
        assert!(d.validate().is_ok());
        assert_eq!(d.layout.sidebar.items.len(), 7);
        assert!(d
            .layout
            .player
            .items
            .iter()
            .any(|a| a.key == "play" && !a.hidden));
    }
    #[test]
    fn menu_rejects_external_actions_and_duplicates() {
        for key in ["https://example.org", "logout"] {
            let mut d = Design::default();
            d.layout.header.items[0].key = key.into();
            assert!(d.validate().is_err());
        }
    }
    #[test]
    fn validates_keyframes_and_control_order() {
        let mut d = Design::default();
        d.layout.player.items.reverse();
        d.layout.sidebar.items[1].hidden = true;
        d.layout.player.like.frames = vec![[4, -12, 90], [0, 0, 100]];
        let data = serde_json::to_string(&d).unwrap();
        let mut restored: Design = serde_json::from_str(&data).unwrap();
        assert!(restored == d && restored.validate().is_ok());
        restored.layout.player.like.frames.push([0, 0, -1]);
        assert!(restored.validate().is_err());
    }
}

use super::{layout::*, Design, Shape};
pub fn preset(key: &str) -> Option<Design> {
    let mut d = Design::default();
    let l = &mut d.layout;
    let (inset, radius, shape, font, position) = match key {
        "forest" => (10, 22, Shape::Arc, 3, 44),
        "plum" => (12, 30, Shape::Wave, 2, 50),
        "midnight" => (8, 18, Shape::Spectrum, 1, 50),
        "nord" => (6, 14, Shape::Line, 3, 50),
        "dracula" => (8, 12, Shape::Wave, 1, 0),
        "tokyo" => (10, 10, Shape::Spectrum, 4, 50),
        "gruvbox" => (6, 4, Shape::Arc, 4, 0),
        "onedark" => (4, 7, Shape::Line, 1, 0),
        "catppuccin" => (12, 26, Shape::Wave, 3, 50),
        "warm" => (10, 20, Shape::Arc, 7, 0),
        "graphite" => (6, 12, Shape::Line, 2, 50),
        "slate" => (5, 10, Shape::Arc, 1, 0),
        "black" => (0, 0, Shape::Line, 1, 0),
        "oled" => (0, 0, Shape::Line, 0, 0),
        _ => return None,
    };
    if inset > 0 {
        for panel in [
            &mut l.sidebar.panel,
            &mut l.header.panel,
            &mut l.player.panel,
        ] {
            panel.inset = inset;
            panel.radius = radius;
            panel.font = font;
        }
        l.header.position = position;
        l.header.radius = radius;
        l.header.profile_radius = radius;
        l.sidebar.radius = radius.min(20);
        l.sidebar.row = 40;
        d.corners.cards = radius.min(18);
        d.corners.covers = radius.min(16);
        d.corners.play = radius.min(18);
    }
    if matches!(key, "tokyo" | "slate") {
        l.sidebar.mode = Mode::Hover;
        l.player.volume.percent = true;
    }
    if matches!(key, "plum" | "catppuccin") {
        l.player.volume.shape = Shape::Wave;
        l.player.cover = 58;
        l.player.cover_width = 58;
        d.amplitude = 3;
        d.waves = 7;
    }
    if matches!(key, "midnight" | "dracula") {
        l.player.top = true;
        l.player.volume.shape = Shape::Spectrum;
    }
    let tint = match key {
        "forest" => [112, 224, 174],
        "plum" => [249, 167, 228],
        "midnight" => [109, 186, 255],
        "tokyo" => [133, 165, 255],
        "dracula" => [190, 147, 249],
        "warm" => [250, 186, 141],
        "nord" => [143, 205, 216],
        "gruvbox" => [250, 191, 67],
        "catppuccin" => [245, 194, 231],
        "onedark" => [97, 175, 239],
        "graphite" => [199, 204, 215],
        "slate" => [159, 203, 222],
        _ => [255, 40, 133],
    };
    if inset > 0 {
        d.progress = Some(tint);
        l.player.volume.progress = Some(tint);
        let empty = tint.map(|b| b / 4 + 24);
        d.rail = Some(empty);
        l.player.volume.rail = Some(empty);
    }
    d.shape = shape;
    Some(d)
}

#[cfg(test)]
mod tests {
    #[test]
    fn builtins_are_valid() {
        for (key, _, _) in super::super::THEMES {
            assert!(super::preset(key).unwrap().validate().is_ok(), "{key}");
        }
    }
}

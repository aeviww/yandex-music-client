use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct ThemePalette {
    pub background: [u8; 3],
    pub surface: [u8; 3],
    pub raised: [u8; 3],
    pub hover: [u8; 3],
    pub text: [u8; 3],
}

impl ThemePalette {
    const fn hex(background: u32, surface: u32, raised: u32, hover: u32, text: u32) -> Self {
        const fn rgb(value: u32) -> [u8; 3] {
            [(value >> 16) as u8, (value >> 8) as u8, value as u8]
        }
        Self {
            background: rgb(background),
            surface: rgb(surface),
            raised: rgb(raised),
            hover: rgb(hover),
            text: rgb(text),
        }
    }
}

impl ThemePalette {
    pub fn is_light(&self) -> bool {
        luminance(rgb(self.background)) > luminance(rgb(self.text))
    }

    /// Panel shades that follow the background and text, so a custom theme
    /// needs only two colours to look complete.
    pub fn derived(background: [u8; 3], text: [u8; 3]) -> Self {
        let shade = |amount| {
            let c = blend(rgb(background), rgb(text), amount);
            [c.r(), c.g(), c.b()]
        };
        let light = luminance(rgb(background)) > luminance(rgb(text));
        let (surface, raised, hover) = if light {
            let c = blend(rgb(background), Color32::WHITE, 0.7);
            ([c.r(), c.g(), c.b()], shade(0.055), shade(0.11))
        } else {
            (shade(0.045), shade(0.09), shade(0.14))
        };
        Self { background, surface, raised, hover, text }
    }
}

impl Default for ThemePalette {
    fn default() -> Self {
        DEFAULT_THEME.palette
    }
}

pub(crate) struct Theme {
    pub key: &'static str,
    pub title: &'static str,
    pub palette: ThemePalette,
    pub accent: [u8; 3],
}
const fn theme(key: &'static str, title: &'static str, c: [u32; 5], accent: u32) -> Theme {
    Theme {
        key,
        title,
        palette: ThemePalette::hex(c[0], c[1], c[2], c[3], c[4]),
        accent: [(accent >> 16) as u8, (accent >> 8) as u8, accent as u8],
    }
}
pub(crate) const DEFAULT_THEME: &Theme = &THEMES[0];
pub(crate) static THEMES: [Theme; 26] = [
    theme("mashiro", "Mashiro", [0x121216, 0x1b1b21, 0x25252d, 0x30303a, 0xf1f0f4], 0xf58aae),
    theme("graphite", "Графит", [0x111214, 0x1b1d20, 0x24272b, 0x2c3035, 0xf3f4f6], 0xc7ccd7),
    theme("black", "Чёрная", [0x09090b, 0x151518, 0x1c1c20, 0x242429, 0xf5f5f7], 0xff4d94),
    theme("oled", "OLED", [0x000000, 0x0c0c0d, 0x161618, 0x212124, 0xffffff], 0xff2885),
    theme("slate", "Сланец", [0x101316, 0x1a2025, 0x222a31, 0x2b353e, 0xedf2f6], 0x9fcbde),
    theme("midnight", "Ночная", [0x090d16, 0x111827, 0x1a2333, 0x222e42, 0xeef4ff], 0x6dbaff),
    theme("glacier", "Ледник", [0x071326, 0x102443, 0x19375e, 0x284c7b, 0xdceeff], 0x7cc4ff),
    theme("tide", "Прилив", [0x061719, 0x0b2528, 0x11373c, 0x194b50, 0xd1fff5], 0x5fe0c8),
    theme("forest", "Лесная", [0x0b100e, 0x141c18, 0x1c2822, 0x26362e, 0xedf7f1], 0x70e0ae),
    theme("sage", "Шалфей", [0x13170d, 0x22291a, 0x333e27, 0x485538, 0xeff7db], 0xb6d17a),
    theme("warm", "Тёплая", [0x100e0d, 0x1a1715, 0x24201d, 0x2d2824, 0xf7f2ed], 0xfaba8d),
    theme("amber", "Янтарь", [0x191109, 0x2b1d10, 0x402c19, 0x573b22, 0xffe7be], 0xffb454),
    theme("sakura", "Сакура", [0x190e16, 0x281621, 0x402234, 0x573047, 0xffe6f2], 0xff9ec4),
    theme("plum", "Сливовая", [0x110d14, 0x1d1721, 0x291f2e, 0x37283e, 0xf8f0fb], 0xe09be8),
    theme("iris", "Ирис", [0x14112a, 0x211d40, 0x342d61, 0x483e80, 0xeae5ff], 0xa99bff),
    theme("nord", "Nord", [0x2e3440, 0x3b4252, 0x434c5e, 0x4c566a, 0xeceff4], 0x88c0d0),
    theme("dracula", "Dracula", [0x282a36, 0x343746, 0x44475a, 0x4d5068, 0xf8f8f2], 0xbd93f9),
    theme("tokyo", "Tokyo Night", [0x1a1b26, 0x24283b, 0x2f3549, 0x3b4261, 0xc8d1f8], 0x7aa2f7),
    theme("gruvbox", "Gruvbox", [0x1d2021, 0x282828, 0x32302f, 0x3c3836, 0xebdbb2], 0xfabd2f),
    theme("onedark", "One Dark", [0x21252b, 0x282c34, 0x333842, 0x3e4451, 0xd0d4dc], 0x61afef),
    theme("catppuccin", "Catppuccin", [0x1e1e2e, 0x252538, 0x313244, 0x45475a, 0xcdd6f4], 0xf5c2e7),
    theme("light", "Mashiro светлая", [0xf7f6f9, 0xffffff, 0xecebf0, 0xe1dfe7, 0x1b1a21], 0xd23c74),
    theme("sky", "Небо", [0xf3f7fb, 0xffffff, 0xe5edf5, 0xd6e2ee, 0x16202b], 0x1f73c9),
    theme("sand", "Песок", [0xf6f1e7, 0xfefbf4, 0xebe3d3, 0xdfd4bf, 0x2c251b], 0xa8572a),
    theme("mint", "Мята", [0xf1f7f3, 0xffffff, 0xe1ece5, 0xd1e1d7, 0x17231c], 0x1f7f55),
    theme("latte", "Latte", [0xeff1f5, 0xfafbfd, 0xe0e3ea, 0xd1d5df, 0x2a2d42], 0x8839ef),
];
pub(crate) fn builtin(key: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|theme| theme.key == key)
}

thread_local! {
    static PALETTE: std::cell::Cell<ThemePalette> = std::cell::Cell::new(DEFAULT_THEME.palette);
    static ACCENT: std::cell::Cell<[u8; 3]> = std::cell::Cell::new(DEFAULT_THEME.accent);
}

pub(super) fn rgb([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub(super) fn background() -> Color32 {
    rgb(PALETTE.get().background)
}
pub(super) fn surface() -> Color32 {
    rgb(PALETTE.get().surface)
}
pub(super) fn raised() -> Color32 {
    rgb(PALETTE.get().raised)
}
pub(super) fn surface_hover() -> Color32 {
    rgb(PALETTE.get().hover)
}
pub(super) fn ink() -> Color32 {
    rgb(PALETTE.get().text)
}
pub(super) fn ink_dim() -> Color32 {
    blend(background(), ink(), 0.68)
}
pub(super) fn ink_muted() -> Color32 {
    blend(background(), ink(), 0.52)
}
pub(super) fn divider() -> Color32 {
    blend(raised(), surface_hover(), 0.72)
}

pub(super) fn accent() -> Color32 {
    readable(rgb(ACCENT.get()), background())
}
pub(super) fn danger() -> Color32 {
    if PALETTE.get().is_light() {
        Color32::from_rgb(196, 43, 55)
    } else {
        Color32::from_rgb(255, 134, 134)
    }
}
pub(super) fn success() -> Color32 {
    if PALETTE.get().is_light() {
        Color32::from_rgb(28, 122, 72)
    } else {
        Color32::from_rgb(132, 218, 164)
    }
}
/// The unfilled part of sliders, switches and progress bars.
pub(super) fn track() -> Color32 {
    blend(background(), ink(), 0.2)
}

pub(super) fn apply_theme(ctx: &Context, palette: ThemePalette, accent: [u8; 3]) {
    PALETTE.set(palette);
    ACCENT.set(accent);
    let id = Id::new("app-palette");
    let changed = ctx.data_mut(|data| {
        if data.get_temp::<(ThemePalette, [u8; 3])>(id) == Some((palette, accent)) {
            false
        } else {
            data.insert_temp(id, (palette, accent));
            true
        }
    });
    if changed {
        install_style(ctx);
    }
}
pub(super) fn refresh_style(ctx: &Context) {
    ctx.data_mut(|d| d.remove::<(ThemePalette, [u8; 3])>(Id::new("app-palette")));
}

fn luminance(color: Color32) -> f32 {
    let c = egui::Rgba::from(color);
    0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b()
}
pub(super) fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
/// Nudges a colour towards the text colour until it can be told from the background.
fn readable(color: Color32, on: Color32) -> Color32 {
    (0..8)
        .map(|step| blend(color, ink(), step as f32 * 0.1))
        .find(|c| contrast(*c, on) >= 2.4)
        .unwrap_or_else(ink)
}
pub(super) fn accent_text(accent: Color32) -> Color32 {
    // White reads well on saturated tones up to here (contrast 3.5 and more).
    if luminance(accent) > 0.25 {
        Color32::from_rgb(20, 18, 22)
    } else {
        Color32::WHITE
    }
}
pub(super) fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let c = [0, 1, 2, 3].map(|i| egui::lerp(a[i] as f32..=b[i] as f32, t) as u8);
    Color32::from_rgba_premultiplied(c[0], c[1], c[2], c[3])
}
fn bold() -> FontFamily {
    FontFamily::Name("Onest bold".into())
}
pub fn style(ctx: &Context) {
    install_fonts(ctx, 0, "", "");
    apply_theme(ctx, DEFAULT_THEME.palette, DEFAULT_THEME.accent)
}
pub(super) const APP_FONTS: [(usize, &str, &str); 9] = [
    (0, "Onest", "onest"),
    (1, "Golos Text", "golos"),
    (2, "Manrope", "manrope"),
    (4, "Minecraft", "pixelify"),
    (3, "JetBrains Mono", "jetbrains"),
    (5, "Системный", "system"),
    (6, "Антиква", "serif"),
    (7, "Моно", "mono"),
    (8, "Свой шрифт", "app-custom"),
];

pub(super) fn preview_font(key: &str, size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(format!("{key}-bold").into()))
}

fn install_file_font(fonts: &mut FontDefinitions, name: &str, paths: &[&str]) -> Option<String> {
    for path in paths {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        if ab_glyph::FontArc::try_from_vec(bytes.clone()).is_ok() {
            fonts
                .font_data
                .insert(name.into(), Arc::new(FontData::from_owned(bytes)));
            return Some(name.to_owned());
        }
    }
    None
}

fn register_family(
    fonts: &mut FontDefinitions,
    key: &str,
    regular: impl IntoIterator<Item = String>,
    heavy: impl IntoIterator<Item = String>,
) {
    for (name, names, base) in [
        (
            key.to_owned(),
            regular.into_iter().collect::<Vec<_>>(),
            "onest",
        ),
        (
            format!("{key}-bold"),
            heavy.into_iter().collect::<Vec<_>>(),
            "onest-bold",
        ),
    ] {
        let fallback = fonts
            .families
            .get(&FontFamily::Name(base.into()))
            .cloned()
            .unwrap_or_else(|| fonts.families[&FontFamily::Proportional].clone());
        let family = ["ph".to_string(), "social-icons".to_string()].into_iter()
            .chain(names)
            .chain(fallback.into_iter().filter(|name| name != "ph" && name != "social-icons"))
            .collect();
        fonts.families.insert(FontFamily::Name(name.into()), family);
    }
}

pub(super) fn install_fonts(ctx: &Context, choice: usize, app_custom: &str, lyrics_custom: &str) {
    let mut f = FontDefinitions::default();
    for (name, data) in [
        ("regular", &include_bytes!("../../fonts/latin450.ttf")[..]),
        ("ru", include_bytes!("../../fonts/cyrillic450.ttf")),
        ("heavy", include_bytes!("../../fonts/latin600.ttf")),
        ("ru-bold", include_bytes!("../../fonts/cyrillic600.ttf")),
        ("ph", include_bytes!("../../fonts/icons.ttf")),
        ("social-icons", include_bytes!("../../fonts/social-icons.ttf")),
    ] {
        f.font_data
            .insert(name.into(), Arc::new(FontData::from_static(data)));
    }
    register_family(
        &mut f,
        "onest",
        ["regular".into(), "ru".into()],
        ["heavy".into(), "ru-bold".into()],
    );
    let fonts: [(&str, [&[u8]; 4]); 4] = [
        (
            "golos",
            [
                include_bytes!("../../fonts/golos-latin450.ttf"),
                include_bytes!("../../fonts/golos-cyrillic450.ttf"),
                include_bytes!("../../fonts/golos-latin600.ttf"),
                include_bytes!("../../fonts/golos-cyrillic600.ttf"),
            ],
        ),
        (
            "manrope",
            [
                include_bytes!("../../fonts/manrope-latin450.ttf"),
                include_bytes!("../../fonts/manrope-cyrillic450.ttf"),
                include_bytes!("../../fonts/manrope-latin600.ttf"),
                include_bytes!("../../fonts/manrope-cyrillic600.ttf"),
            ],
        ),
        (
            "jetbrains",
            [
                include_bytes!("../../fonts/jetbrains-latin450.ttf"),
                include_bytes!("../../fonts/jetbrains-cyrillic450.ttf"),
                include_bytes!("../../fonts/jetbrains-latin600.ttf"),
                include_bytes!("../../fonts/jetbrains-cyrillic600.ttf"),
            ],
        ),
        (
            "pixelify",
            [
                include_bytes!("../../fonts/pixelify-latin450.ttf"),
                include_bytes!("../../fonts/pixelify-cyrillic450.ttf"),
                include_bytes!("../../fonts/pixelify-latin600.ttf"),
                include_bytes!("../../fonts/pixelify-cyrillic600.ttf"),
            ],
        ),
    ];
    for (key, assets) in fonts {
        let names = [0, 1, 2, 3].map(|n| format!("{key}{n}"));
        for (name, data) in names.iter().zip(assets) {
            f.font_data
                .insert(name.clone(), Arc::new(FontData::from_static(data)));
        }
        register_family(
            &mut f,
            key,
            names[..2].iter().cloned(),
            names[2..].iter().cloned(),
        );
    }

    for (key, regular, heavy) in [
        (
            "system",
            &[
                "C:/Windows/Fonts/segoeui.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            ][..],
            &[
                "C:/Windows/Fonts/segoeuib.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            ][..],
        ),
        (
            "serif",
            &[
                "C:/Windows/Fonts/georgia.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
            ][..],
            &[
                "C:/Windows/Fonts/georgiab.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf",
            ][..],
        ),
        (
            "mono",
            &[
                "C:/Windows/Fonts/consola.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            ][..],
            &[
                "C:/Windows/Fonts/consolab.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf",
            ][..],
        ),
        ("app-custom", &[app_custom][..], &[app_custom][..]),
        ("custom", &[lyrics_custom][..], &[lyrics_custom][..]),
    ] {
        let regular = install_file_font(&mut f, &format!("{key}-regular-file"), regular);
        let heavy = if key == "app-custom" || key == "custom" {
            regular.clone()
        } else {
            install_file_font(&mut f, &format!("{key}-bold-file"), heavy)
                .or_else(|| regular.clone())
        };
        let regular = regular.or_else(|| (key == "mono").then(|| "jetbrains0".into()));
        let heavy = heavy.or_else(|| (key == "mono").then(|| "jetbrains2".into()));
        register_family(&mut f, key, regular, heavy);
    }
    let key = APP_FONTS
        .iter()
        .find(|(index, _, _)| *index == choice)
        .map_or("onest", |(_, _, key)| *key);
    let normal = f.families[&FontFamily::Name(key.into())].clone();
    let heavy = f.families[&FontFamily::Name(format!("{key}-bold").into())].clone();
    f.families.insert(FontFamily::Proportional, normal);
    f.families.insert(bold(), heavy);
    #[cfg(windows)]
    add_japanese_fallback(&mut f);
    ctx.set_fonts(f);
}

#[cfg(windows)]
fn add_japanese_fallback(fonts: &mut FontDefinitions) {
    static FONT: std::sync::OnceLock<Option<Arc<FontData>>> = std::sync::OnceLock::new();
    let font = FONT.get_or_init(|| {
        let directory = std::path::PathBuf::from(std::env::var_os("WINDIR")?).join("Fonts");
        ["YuGothR.ttc", "meiryo.ttc", "msgothic.ttc"]
            .into_iter()
            .find_map(|name| {
                let bytes = std::fs::read(directory.join(name)).ok()?;
                ab_glyph::FontRef::try_from_slice(&bytes).ok()?;
                Some(Arc::new(FontData::from_owned(bytes)))
            })
    });
    if let Some(font) = font {
        let name = "japanese-fallback";
        fonts.font_data.insert(name.into(), font.clone());
        for family in fonts.families.values_mut() {
            family.push(name.into());
        }
    }
}

#[cfg(all(test, windows))]
#[test]
fn windows_japanese_glyphs_are_available_in_text_families() {
    let mut fonts = FontDefinitions::default();
    add_japanese_fallback(&mut fonts);
    // Some Windows Server installations omit Japanese system fonts.
    if !fonts.font_data.contains_key("japanese-fallback") {
        return;
    }
    let ctx = Context::default();
    install_fonts(&ctx, 0, "", "");
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        ctx.fonts(|fonts| {
            for family in [
                FontFamily::Proportional,
                bold(),
                FontFamily::Name("golos-bold".into()),
            ] {
                let font = FontId::new(14., family);
                for character in "日本語の曲テスト".chars() {
                    assert!(fonts.has_glyph(&font, character), "Missing {character} in {font:?}");
                }
            }
        });
    });
}

fn install_style(ctx: &Context) {
    let mut s = (*ctx.style()).clone();
    s.visuals = if PALETTE.get().is_light() {
        Visuals::light()
    } else {
        Visuals::dark()
    };
    s.text_styles.insert(TextStyle::Body, font(13., false));
    s.text_styles.insert(TextStyle::Button, font(13., false));
    s.text_styles.insert(TextStyle::Small, font(11.5, false));
    s.text_styles.insert(TextStyle::Heading, font(20., true));
    s.visuals.panel_fill = background();
    s.visuals.override_text_color = Some(ink());
    s.visuals.extreme_bg_color = surface();
    s.visuals.widgets.inactive.bg_fill = surface_hover();
    s.visuals.widgets.inactive.weak_bg_fill = surface();
    for widget in [
        &mut s.visuals.widgets.inactive,
        &mut s.visuals.widgets.hovered,
        &mut s.visuals.widgets.active,
    ] {
        widget.corner_radius = studio::corners().buttons.into();
        widget.bg_stroke = Stroke::new(1.0_f32, divider());
        widget.expansion = 0.;
    }
    s.visuals.widgets.hovered.bg_fill = surface_hover();
    s.visuals.widgets.hovered.weak_bg_fill = surface_hover();
    s.visuals.widgets.active.bg_fill = surface_hover();
    s.visuals.widgets.active.weak_bg_fill = surface_hover();
    s.visuals.window_fill = raised();
    s.visuals.window_stroke = Stroke::new(1.0_f32, divider());
    s.spacing.menu_margin = Margin::same(6);
    s.spacing.item_spacing = vec2(6., 4.);
    s.spacing.button_padding = vec2(10., 6.);
    s.visuals.window_corner_radius = studio::corners().windows.into();
    s.visuals.selection.bg_fill = blend(background(), accent(), 0.42);
    s.visuals.selection.stroke = Stroke::new(1.0_f32, ink());
    s.visuals.hyperlink_color = accent();
    s.visuals.error_fg_color = danger();
    s.visuals.popup_shadow = shadow();
    s.visuals.window_shadow = shadow();
    ctx.set_style(s);
}
pub(super) fn font(size: f32, heavy: bool) -> FontId {
    FontId::new(
        size,
        if heavy {
            bold()
        } else {
            FontFamily::Proportional
        },
    )
}
pub(super) fn label(ui: &mut Ui, s: impl Into<String>, size: f32, heavy: bool, c: Color32) {
    ui.add(Label::new(RichText::new(s).font(font(size, heavy)).color(c)).truncate());
}
pub(super) fn heading(ui: &mut Ui, s: &str) {
    ui.add_space(14.);
    label(ui, s, 18., true, ink());
    ui.add_space(8.);
}
pub(super) fn outline_button(ui: &mut Ui, title: &str, width: f32) -> bool {
    let response = btn(ui, title, width, 33., Color32::TRANSPARENT, ink_dim(), 13.);
    ui.painter().rect_stroke(
        response.rect,
        studio::corners().buttons,
        Stroke::new(1.0_f32, divider()),
        StrokeKind::Inside,
    );
    response.clicked()
}
/// Icon-only neighbour of `outline_button`: the same height, border and corners.
pub(super) fn tool_button(ui: &mut Ui, glyph: &str, tip: &str, color: Color32) -> bool {
    let (r, response) = ui.allocate_exact_size(Vec2::splat(33.), Sense::click());
    let t = ui.ctx().animate_bool_with_time(
        response.id.with("hover"),
        response.hovered(),
        ui.style().animation_time,
    );
    let radius = studio::corners().buttons;
    ui.painter().rect(
        r,
        radius,
        blend(Color32::TRANSPARENT, divider(), t),
        Stroke::new(1.0_f32, if response.has_focus() { accent() } else { divider() }),
        StrokeKind::Inside,
    );
    ui.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        glyph,
        font(16., false),
        if color == ink_dim() { blend(color, ink(), t) } else { color },
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, tip));
    response.on_hover_text(tip).on_hover_cursor(CursorIcon::PointingHand).clicked()
}
/// The same button opening a menu.
pub(super) fn tool_menu(ui: &mut Ui, glyph: &str, tip: &str, width: f32, contents: impl FnOnce(&mut Ui)) {
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = Vec2::ZERO;
        let widgets = &mut ui.visuals_mut().widgets;
        for widget in [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
            &mut widgets.open,
        ] {
            widget.expansion = 0.;
            widget.bg_stroke = Stroke::new(1.0_f32, divider());
            widget.weak_bg_fill = divider();
        }
        widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        egui::menu::menu_custom_button(
            ui,
            Button::new(RichText::new(glyph).font(font(16., false)).color(ink_dim()))
                .corner_radius(studio::corners().buttons)
                .min_size(Vec2::splat(33.)),
            |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = 1.;
                ui.spacing_mut().button_padding = vec2(9., 5.);
                ui.spacing_mut().interact_size.y = 27.;
                contents(ui);
            },
        )
        .response
        .on_hover_text(tip);
    });
}
pub(super) fn btn(
    ui: &mut Ui,
    s: &str,
    w: f32,
    h: f32,
    bg: Color32,
    fg: Color32,
    size: f32,
) -> Response {
    let (r, res) = ui.allocate_exact_size(vec2(w.max(1.), h.max(1.)), Sense::click());
    let hover = res.hovered();
    let hover_fill = if bg == ink() {
        blend(ink(), background(), 0.14)
    } else if bg == Color32::TRANSPARENT || bg == surface() || bg == surface_hover() {
        divider()
    } else {
        bg.gamma_multiply(0.85)
    };
    let t = ui
        .ctx()
        .animate_bool_with_time(res.id.with("hover"), hover, ui.style().animation_time);
    let down = ui.ctx().animate_bool_with_time(
        res.id.with("down"),
        res.is_pointer_button_down_on(),
        ui.style().animation_time * 0.6,
    );
    let fill = blend(bg, hover_fill, t);
    if res.has_focus() {
        ui.painter().rect_stroke(
            r.expand(1.),
            if w == h { h / 2. } else { studio::corners().buttons as f32 } + 1.,
            Stroke::new(1.5_f32, accent()),
            StrokeKind::Outside,
        );
    }
    ui.painter()
        .rect_filled(r.shrink(down * 1.2), if w == h { h / 2. } else { studio::corners().buttons as f32 }, fill);
    ui.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        s,
        font(size, size >= 13. && size <= 16. && s.chars().count() > 1),
        if fg == ink_dim() {
            blend(ink_dim(), ink(), t)
        } else {
            fg
        },
    );
    res.on_hover_cursor(CursorIcon::PointingHand)
}
pub(super) fn icon(ui: &mut Ui, s: &str, tip: &str, c: Color32) -> bool {
    btn(ui, s, 30., 30., Color32::TRANSPARENT, c, 17.)
        .on_hover_text(tip)
        .clicked()
}
fn text_width(ui: &Ui, s: &str, size: f32) -> f32 {
    ui.painter()
        .layout_no_wrap(s.into(), font(size, true), ink())
        .size()
        .x
}
pub(super) fn pill(ui: &mut Ui, s: &str, on: bool) -> bool {
    let w = text_width(ui, s, 13.) + 26.;
    btn(
        ui,
        s,
        w,
        32.,
        if on { surface_hover() } else { raised() },
        if on { ink() } else { ink_dim() },
        13.,
    )
    .clicked()
}
/// The one action a dialog or page is about.
pub(super) fn primary(ui: &mut Ui, s: &str) -> bool {
    let w = text_width(ui, s, 13.) + 34.;
    btn(ui, s, w, 34., accent(), accent_text(accent()), 13.).clicked()
}
pub(super) fn secondary(ui: &mut Ui, s: &str) -> bool {
    let w = text_width(ui, s, 13.) + 30.;
    btn(ui, s, w, 34., raised(), ink(), 13.).clicked()
}
/// Confirms something that cannot be undone.
pub(super) fn destructive(ui: &mut Ui, s: &str) -> bool {
    let w = text_width(ui, s, 13.) + 34.;
    btn(ui, s, w, 34., danger(), accent_text(danger()), 13.).clicked()
}
pub(super) fn error_text(ui: &mut Ui, text: &str) {
    ui.add(Label::new(RichText::new(text).font(font(12.5, false)).color(danger())).wrap());
}
pub(super) fn note(ui: &mut Ui, text: &str) {
    ui.add(Label::new(RichText::new(text).font(font(12.5, false)).color(ink_dim())).wrap());
}
pub(super) fn shadow() -> egui::Shadow {
    egui::Shadow {
        offset: [0, 10],
        blur: 36,
        spread: 0,
        color: Color32::from_black_alpha(if PALETTE.get().is_light() { 34 } else { 110 }),
    }
}
/// Shared by every modal window.
pub(super) fn dialog() -> egui::Frame {
    egui::Frame::new()
        .fill(blend(background(), surface(), 0.75))
        .stroke(Stroke::new(1.0_f32, divider()))
        .corner_radius(studio::corners().windows)
        .shadow(shadow())
        .inner_margin(24)
}
/// A segmented control: one choice out of a few short ones.
pub(super) fn segments<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> bool {
    let mut changed = false;
    let widths: Vec<f32> = options.iter().map(|(_, s)| text_width(ui, s, 13.) + 24.).collect();
    let radius = studio::corners().buttons;
    let paint = |ui: &mut Ui, changed: &mut bool| {
        ui.spacing_mut().item_spacing = vec2(2., 2.);
        for ((key, title), width) in options.iter().zip(&widths) {
            let on = value == key;
            let response = btn(
                ui,
                title,
                *width,
                28.,
                if on { surface_hover() } else { Color32::TRANSPARENT },
                if on { ink() } else { ink_dim() },
                13.,
            );
            response.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, on, *title));
            if response.clicked() && !on {
                *value = *key;
                *changed = true;
            }
        }
    };
    let total = widths.iter().sum::<f32>() + 2. * widths.len() as f32 + 4.;
    let fits = total <= ui.available_width();
    let mut paint = paint;
    egui::Frame::new()
        .fill(raised())
        .corner_radius(radius.saturating_add(3).min(20))
        .inner_margin(3)
        .show(ui, |ui| {
            // Row parents may be right-to-left; the choices always read left to right.
            ui.allocate_ui_with_layout(
                vec2(total.min(ui.available_width()), 28.),
                Layout::left_to_right(Align::Center).with_main_wrap(!fits),
                |ui| paint(ui, &mut changed),
            );
        });
    changed
}
pub(super) fn line(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.), Sense::hover());
    ui.painter().rect_filled(r, 0., divider());
}
pub(super) fn panel() -> egui::Frame {
    egui::Frame::new().fill(background()).inner_margin(0)
}
pub(super) fn field(ui: &mut Ui, t: &mut String, hint: &str, w: f32, secret: bool) -> Response {
    input(ui, t, hint, vec2(w, 36.), secret)
}

pub(super) fn input(ui: &mut Ui, t: &mut String, hint: &str, size: Vec2, secret: bool) -> Response {
    let search = hint.starts_with("\u{e001}");
    let (rect, field) = ui.allocate_exact_size(vec2(size.x.max(60.), size.y), Sense::hover());
    ui.painter().rect_filled(rect, studio::corners().fields, surface());
    let mut inner = rect.shrink2(vec2(13., 4.));
    if search {
        ui.painter().text(
            inner.left_center(),
            Align2::LEFT_CENTER,
            MAGNIFYING_GLASS,
            font(16., false),
            ink_dim(),
        );
        inner.min.x += 24.;
    }
    let hint = if search {
        hint.trim_start_matches("\u{e001}").trim()
    } else {
        hint
    };
    // The parent already reserved the whole field. Placing the edit on it
    // directly moves the horizontal cursor back to the inset edit rectangle.
    let mut edit_ui = ui.new_child(UiBuilder::new().id_salt(field.id).max_rect(inner));
    let r = edit_ui.put(
        inner,
        TextEdit::singleline(t)
            .frame(false)
            .margin(0)
            .hint_text(RichText::new(hint).color(ink_muted()))
            .font(font(13., false))
            .password(secret)
            .desired_width(inner.width())
            .vertical_align(Align::Center),
    );
    let t = ui.ctx().animate_bool_with_time(
        r.id.with("outline"),
        rect.contains(ui.input(|i| i.pointer.hover_pos().unwrap_or(pos2(-1., -1.))))
            || r.has_focus(),
        ui.style().animation_time,
    );
    ui.painter().rect_stroke(
        rect,
        studio::corners().fields,
        Stroke::new(1.0_f32, blend(divider(), ink_muted(), t)),
        StrokeKind::Inside,
    );
    r
}
pub(super) fn search_and_refresh(
    ui: &mut Ui,
    text: &mut String,
    hint: &str,
    busy: bool,
    expand: bool,
) -> bool {
    let width = ui.available_width();
    let action_width = 92.;
    let gap = 8.;
    let beside = width >= 225.;
    let mut refreshed = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(gap, 6.);
        let available = if beside {
            width - action_width - gap
        } else {
            width
        };
        let field_width = if expand {
            available
        } else {
            available.min(244.)
        };
        field(ui, text, hint, field_width.max(60.), false);
        refreshed = ui
            .add_enabled_ui(!busy, |ui| {
                outline_button(
                    ui,
                    if busy {
                        "Обновляем…"
                    } else {
                        "Обновить"
                    },
                    action_width,
                )
            })
            .inner;
    });
    refreshed
}

pub(super) fn filled_slider(ui: &mut Ui, slider: Slider<'_>) -> Response {
    ui.scope(|ui| {
        // egui extends the fill past the handle by the inactive widget radius.
        let radius = (ui.spacing().slider_rail_height / 2.) as u8;
        ui.visuals_mut().widgets.inactive.corner_radius = egui::CornerRadius::same(radius);
        ui.add(slider.trailing_fill(true))
    })
    .inner
}

#[test]
fn slider_fill_stays_on_the_rail_with_rounded_buttons() {
    let render_slider = |button_radius, mut value| {
        let ctx = Context::default();
        let rail_color = Color32::from_rgb(27, 38, 49);
        let fill_color = Color32::from_rgb(199, 31, 123);
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                ui.visuals_mut().widgets.inactive.corner_radius =
                    egui::CornerRadius::same(button_radius);
                ui.visuals_mut().widgets.inactive.bg_fill = rail_color;
                ui.visuals_mut().selection.bg_fill = fill_color;
                filled_slider(ui, Slider::new(&mut value, 0..=100).show_value(false));
                assert_eq!(
                    ui.visuals().widgets.inactive.corner_radius,
                    egui::CornerRadius::same(button_radius)
                );
            });
        });
        let rect = |fill| {
            output.shapes.iter().find_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.fill == fill => Some(rect.rect),
                _ => None,
            }).unwrap()
        };
        (rect(rail_color), rect(fill_color))
    };

    for value in [50, 100] {
        let (rail, fill) = render_slider(40, value);
        assert!(rail.contains_rect(fill));
        assert_eq!((rail, fill), render_slider(0, value));
    }
}

pub(super) fn controls(ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    if btn(ui, X, 44., 42., Color32::TRANSPARENT, ink_dim(), 15.).clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Close)
    }
    let maximize = || {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(
            !ctx.input(|i| i.viewport().maximized.unwrap_or_default()),
        ))
    };
    if btn(ui, SQUARE, 44., 42., Color32::TRANSPARENT, ink_dim(), 14.).clicked() {
        maximize()
    }
    if btn(ui, MINUS, 44., 42., Color32::TRANSPARENT, ink_dim(), 16.).clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Minimized(true))
    }
}
pub(super) fn drag(ui: &mut Ui, w: f32) {
    let (_, response) = ui.allocate_exact_size(vec2(w.max(1.), 42.), Sense::click_and_drag());
    drag_response(&response);
}

pub(super) fn drag_response(response: &Response) {
    let ctx = &response.ctx;
    if response.drag_started_by(PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if response.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(
            !ctx.input(|i| i.viewport().maximized.unwrap_or_default()),
        ));
    }
}

#[test]
fn builtin_themes_stay_readable() {
    for theme in &THEMES {
        let p = theme.palette;
        let bg = rgb(p.background);
        let dim = blend(bg, rgb(p.text), 0.68);
        for on in [p.background, p.surface, p.raised] {
            let value = contrast(dim, rgb(on));
            assert!(value >= 4., "{}: secondary text {value:.2}", theme.key);
        }
        let value = contrast(rgb(theme.accent), bg);
        assert!(value >= 3., "{}: accent {value:.2}", theme.key);
        let value = contrast(accent_text(rgb(theme.accent)), rgb(theme.accent));
        assert!(value >= 3.5, "{}: text on accent {value:.2}", theme.key);
        assert_eq!(THEMES.iter().filter(|other| other.key == theme.key).count(), 1);
    }
}

#[test]
fn derived_shades_step_away_from_the_background() {
    for (background, text) in [([18, 18, 22], [241, 240, 244]), ([247, 246, 249], [27, 26, 33])] {
        let p = ThemePalette::derived(background, text);
        let step = |c| contrast(rgb(c), rgb(background));
        assert!(step(p.hover) > step(p.raised) && step(p.raised) > 1.05);
        assert_eq!(p.is_light(), background[0] > 100);
    }
}

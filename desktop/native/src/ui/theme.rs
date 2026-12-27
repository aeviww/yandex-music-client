use super::*;

pub(super) const WHITE: Color32 = Color32::WHITE;
pub(super) const DIM: Color32 = Color32::from_gray(164);
pub(super) const MUTED: Color32 = Color32::from_gray(132);
pub(super) const SURFACE: Color32 = Color32::from_gray(11);
pub(super) const ACTIVE: Color32 = Color32::from_gray(20);
pub(super) const LINE: Color32 = Color32::from_gray(25);
pub(super) const CONTROL_RADIUS: u8 = 8;
pub(super) const ART_RADIUS: u8 = 10;

pub(super) fn accent_text(accent: Color32) -> Color32 {
    let linear = egui::Rgba::from(accent);
    let luminance = 0.2126 * linear.r() + 0.7152 * linear.g() + 0.0722 * linear.b();
    if luminance > 0.179 {
        Color32::BLACK
    } else {
        WHITE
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
    install_fonts(ctx, 0, "");
    install_style(ctx)
}
pub(super) fn install_fonts(ctx: &Context, choice: usize, custom: &str) {
    let mut f = FontDefinitions::default();
    for (name, data) in [
        ("regular", &include_bytes!("../../fonts/latin450.ttf")[..]),
        ("ru", include_bytes!("../../fonts/cyrillic450.ttf")),
        ("heavy", include_bytes!("../../fonts/latin700.ttf")),
        ("ru-bold", include_bytes!("../../fonts/cyrillic700.ttf")),
        ("ph", include_bytes!("../../fonts/icons.ttf")),
    ] {
        f.font_data
            .insert(name.into(), Arc::new(FontData::from_static(data)));
    }
    let family = f.families.get_mut(&FontFamily::Proportional).unwrap();
    family.splice(0..0, ["regular".into(), "ru".into(), "ph".into()]);
    let mut b = family.clone();
    b.splice(0..2, ["heavy".into(), "ru-bold".into()]);
    f.families.insert(bold(), b);
    let fonts: [(&str, [&[u8]; 4]); 4] = [
        (
            "golos",
            [
                include_bytes!("../../fonts/golos-latin450.ttf"),
                include_bytes!("../../fonts/golos-cyrillic450.ttf"),
                include_bytes!("../../fonts/golos-latin700.ttf"),
                include_bytes!("../../fonts/golos-cyrillic700.ttf"),
            ],
        ),
        (
            "manrope",
            [
                include_bytes!("../../fonts/manrope-latin450.ttf"),
                include_bytes!("../../fonts/manrope-cyrillic450.ttf"),
                include_bytes!("../../fonts/manrope-latin700.ttf"),
                include_bytes!("../../fonts/manrope-cyrillic700.ttf"),
            ],
        ),
        (
            "jetbrains",
            [
                include_bytes!("../../fonts/jetbrains-latin450.ttf"),
                include_bytes!("../../fonts/jetbrains-cyrillic450.ttf"),
                include_bytes!("../../fonts/jetbrains-latin700.ttf"),
                include_bytes!("../../fonts/jetbrains-cyrillic700.ttf"),
            ],
        ),
        (
            "pixelify",
            [
                include_bytes!("../../fonts/pixelify-latin450.ttf"),
                include_bytes!("../../fonts/pixelify-cyrillic450.ttf"),
                include_bytes!("../../fonts/pixelify-latin700.ttf"),
                include_bytes!("../../fonts/pixelify-cyrillic700.ttf"),
            ],
        ),
    ];
    for (i, (key, assets)) in fonts.iter().enumerate() {
        let names = [0, 1, 2, 3].map(|n| format!("{key}{n}"));
        for (name, data) in names.iter().zip(assets) {
            f.font_data
                .insert(name.clone(), Arc::new(FontData::from_static(data)));
        }
        let mut family = vec![names[0].clone(), names[1].clone()];
        family.extend(f.families[&FontFamily::Proportional].clone());
        f.families.insert(FontFamily::Name((*key).into()), family);
        if choice == i + 1 {
            f.families
                .get_mut(&FontFamily::Proportional)
                .unwrap()
                .splice(0..0, names[..2].iter().cloned());
            f.families
                .get_mut(&bold())
                .unwrap()
                .splice(0..0, names[2..].iter().cloned());
        }
    }
    for (name, path) in [
        ("serif", "C:/Windows/Fonts/georgiab.ttf"),
        ("custom", custom),
    ] {
        let mut family = f.families[&bold()].clone();
        if let Ok(bytes) = std::fs::read(path) {
            if ab_glyph::FontArc::try_from_vec(bytes.clone()).is_ok() {
                f.font_data
                    .insert(name.into(), Arc::new(FontData::from_owned(bytes)));
                family.insert(0, name.into());
            }
        }
        f.families.insert(FontFamily::Name(name.into()), family);
    }
    ctx.set_fonts(f);
}
fn install_style(ctx: &Context) {
    let mut s = (*ctx.style()).clone();
    s.visuals = Visuals::dark();
    s.text_styles.insert(TextStyle::Body, font(13., false));
    s.text_styles.insert(TextStyle::Button, font(13., false));
    s.text_styles.insert(TextStyle::Small, font(11.5, false));
    s.text_styles.insert(TextStyle::Heading, font(20., true));
    s.visuals.panel_fill = Color32::BLACK;
    s.visuals.override_text_color = Some(WHITE);
    s.visuals.extreme_bg_color = SURFACE;
    s.visuals.widgets.inactive.bg_fill = ACTIVE;
    s.visuals.widgets.inactive.weak_bg_fill = SURFACE;
    for widget in [
        &mut s.visuals.widgets.inactive,
        &mut s.visuals.widgets.hovered,
        &mut s.visuals.widgets.active,
    ] {
        widget.corner_radius = 7.into();
        widget.bg_stroke = Stroke::new(1.0_f32, LINE);
        widget.expansion = 0.;
    }
    s.visuals.widgets.hovered.bg_fill = ACTIVE;
    s.visuals.widgets.hovered.weak_bg_fill = ACTIVE;
    s.visuals.widgets.active.bg_fill = ACTIVE;
    s.visuals.widgets.active.weak_bg_fill = ACTIVE;
    s.visuals.window_fill = SURFACE;
    s.visuals.window_stroke = Stroke::new(1.0_f32, LINE);
    s.spacing.menu_margin = Margin::same(6);
    s.spacing.item_spacing = vec2(6., 4.);
    s.spacing.button_padding = vec2(10., 6.);
    s.visuals.window_corner_radius = 12.into();
    s.visuals.selection.bg_fill = Color32::from_gray(55);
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
    label(ui, s, 18., true, WHITE);
    ui.add_space(8.);
}
pub(super) fn outline_button(ui: &mut Ui, title: &str, width: f32) -> bool {
    let response = btn(ui, title, width, 33., Color32::TRANSPARENT, DIM, 13.);
    ui.painter().rect_stroke(
        response.rect,
        CONTROL_RADIUS,
        Stroke::new(1.0_f32, LINE),
        StrokeKind::Inside,
    );
    response.clicked()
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
    let hover_fill = if bg == WHITE {
        Color32::from_gray(218)
    } else if bg == Color32::TRANSPARENT || bg == SURFACE || bg == ACTIVE {
        LINE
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
            8.,
            Stroke::new(1.0_f32, DIM),
            StrokeKind::Outside,
        );
    }
    ui.painter()
        .rect_filled(r.shrink(down * 1.2), if w == h { h / 2. } else { 8. }, fill);
    ui.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        s,
        font(size, size >= 13. && size <= 16. && s.chars().count() > 1),
        if fg == DIM { blend(DIM, WHITE, t) } else { fg },
    );
    res.on_hover_cursor(CursorIcon::PointingHand)
}
pub(super) fn icon(ui: &mut Ui, s: &str, tip: &str, c: Color32) -> bool {
    btn(ui, s, 30., 30., Color32::TRANSPARENT, c, 18.)
        .on_hover_text(tip)
        .clicked()
}
pub(super) fn pill(ui: &mut Ui, s: &str, on: bool) -> bool {
    let w = ui
        .painter()
        .layout_no_wrap(s.into(), font(13., true), WHITE)
        .size()
        .x
        + 26.;
    btn(
        ui,
        s,
        w,
        32.,
        if on { ACTIVE } else { SURFACE },
        if on { WHITE } else { DIM },
        13.,
    )
    .clicked()
}
pub(super) fn line(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.), Sense::hover());
    ui.painter().rect_filled(r, 0., LINE);
}
pub(super) fn panel() -> egui::Frame {
    egui::Frame::new().fill(Color32::BLACK).inner_margin(0)
}
pub(super) fn field(ui: &mut Ui, t: &mut String, hint: &str, w: f32, secret: bool) -> Response {
    input(ui, t, hint, vec2(w, 36.), secret)
}

pub(super) fn input(ui: &mut Ui, t: &mut String, hint: &str, size: Vec2, secret: bool) -> Response {
    let search = hint.starts_with("\u{e001}");
    let (rect, _) = ui.allocate_exact_size(vec2(size.x.max(60.), size.y), Sense::hover());
    ui.painter().rect_filled(rect, CONTROL_RADIUS, SURFACE);
    let mut inner = rect.shrink2(vec2(13., 4.));
    if search {
        ui.painter().text(
            inner.left_center(),
            Align2::LEFT_CENTER,
            MAGNIFYING_GLASS,
            font(16., false),
            DIM,
        );
        inner.min.x += 24.;
    }
    let hint = if search {
        hint.trim_start_matches("\u{e001}").trim()
    } else {
        hint
    };
    let r = ui.put(
        inner,
        TextEdit::singleline(t)
            .frame(false)
            .margin(0)
            .hint_text(RichText::new(hint).color(MUTED))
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
        CONTROL_RADIUS,
        Stroke::new(1.0_f32, blend(LINE, Color32::from_gray(68), t)),
        StrokeKind::Inside,
    );
    r
}
pub(super) fn controls(ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    if btn(ui, X, 44., 42., Color32::TRANSPARENT, DIM, 15.).clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Close)
    }
    let maximize = || {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(
            !ctx.input(|i| i.viewport().maximized.unwrap_or_default()),
        ))
    };
    if btn(ui, SQUARE, 44., 42., Color32::TRANSPARENT, DIM, 14.).clicked() {
        maximize()
    }
    if btn(ui, MINUS, 44., 42., Color32::TRANSPARENT, DIM, 16.).clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Minimized(true))
    }
}
pub(super) fn drag(ui: &mut Ui, w: f32) {
    let (_, r) = ui.allocate_exact_size(vec2(w.max(1.), 42.), Sense::click_and_drag());
    if r.drag_started() {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag)
    }
    if r.double_clicked() {
        ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(
            !ui.input(|i| i.viewport().maximized.unwrap_or_default()),
        ))
    }
}

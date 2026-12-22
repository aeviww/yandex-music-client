mod lyrics;
mod mini;
mod panels;
pub(crate) use lyrics::LyricsStyle;
use panels::mini_button;
mod playback;
mod settings;
mod stats;
use super::*;
use music::{artist, clock};
const WHITE: Color32 = Color32::WHITE;
const DIM: Color32 = Color32::from_gray(166);
const SURFACE: Color32 = Color32::from_gray(12);
const ACTIVE: Color32 = Color32::from_gray(22);
const LINE: Color32 = Color32::from_gray(26);
fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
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
fn install_fonts(ctx: &Context, choice: usize, custom: &str) {
    let mut f = FontDefinitions::default();
    for (name, data) in [
        ("regular", &include_bytes!("../fonts/latin450.ttf")[..]),
        ("ru", include_bytes!("../fonts/cyrillic450.ttf")),
        ("heavy", include_bytes!("../fonts/latin700.ttf")),
        ("ru-bold", include_bytes!("../fonts/cyrillic700.ttf")),
        ("ph", include_bytes!("../fonts/icons.ttf")),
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
                include_bytes!("../fonts/golos-latin450.ttf"),
                include_bytes!("../fonts/golos-cyrillic450.ttf"),
                include_bytes!("../fonts/golos-latin700.ttf"),
                include_bytes!("../fonts/golos-cyrillic700.ttf"),
            ],
        ),
        (
            "manrope",
            [
                include_bytes!("../fonts/manrope-latin450.ttf"),
                include_bytes!("../fonts/manrope-cyrillic450.ttf"),
                include_bytes!("../fonts/manrope-latin700.ttf"),
                include_bytes!("../fonts/manrope-cyrillic700.ttf"),
            ],
        ),
        (
            "jetbrains",
            [
                include_bytes!("../fonts/jetbrains-latin450.ttf"),
                include_bytes!("../fonts/jetbrains-cyrillic450.ttf"),
                include_bytes!("../fonts/jetbrains-latin700.ttf"),
                include_bytes!("../fonts/jetbrains-cyrillic700.ttf"),
            ],
        ),
        (
            "pixelify",
            [
                include_bytes!("../fonts/pixelify-latin450.ttf"),
                include_bytes!("../fonts/pixelify-cyrillic450.ttf"),
                include_bytes!("../fonts/pixelify-latin700.ttf"),
                include_bytes!("../fonts/pixelify-cyrillic700.ttf"),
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
    s.visuals.widgets.hovered.bg_fill = Color32::from_gray(30);
    s.visuals.widgets.hovered.weak_bg_fill = Color32::from_gray(30);
    s.visuals.widgets.active.bg_fill = ACTIVE;
    s.visuals.widgets.active.weak_bg_fill = ACTIVE;
    s.visuals.window_fill = Color32::from_gray(20);
    s.visuals.window_stroke = Stroke::new(1.0_f32, LINE);
    s.spacing.menu_margin = Margin::same(6);
    s.spacing.item_spacing = vec2(6., 4.);
    s.spacing.button_padding = vec2(12., 8.);
    s.visuals.window_corner_radius = 9.into();
    ctx.set_style(s);
}
fn font(size: f32, heavy: bool) -> FontId {
    FontId::new(
        size,
        if heavy {
            bold()
        } else {
            FontFamily::Proportional
        },
    )
}
fn label(ui: &mut Ui, s: impl Into<String>, size: f32, heavy: bool, c: Color32) {
    ui.add(Label::new(RichText::new(s).font(font(size, heavy)).color(c)).truncate());
}
fn heading(ui: &mut Ui, s: &str) {
    ui.add_space(14.);
    label(ui, s, 18., true, WHITE);
    ui.add_space(8.);
}
fn btn(ui: &mut Ui, s: &str, w: f32, h: f32, bg: Color32, fg: Color32, size: f32) -> Response {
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
fn icon(ui: &mut Ui, s: &str, tip: &str, c: Color32) -> bool {
    btn(ui, s, 30., 30., Color32::TRANSPARENT, c, 18.)
        .on_hover_text(tip)
        .clicked()
}
fn pill(ui: &mut Ui, s: &str, on: bool) -> bool {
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
fn line(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.), Sense::hover());
    ui.painter().rect_filled(r, 0., LINE);
}
fn panel() -> egui::Frame {
    egui::Frame::new().fill(Color32::BLACK).inner_margin(0)
}
fn field(ui: &mut Ui, t: &mut String, hint: &str, w: f32, secret: bool) -> Response {
    let search = hint.starts_with("\u{e001}");
    let (rect, _) = ui.allocate_exact_size(vec2(w.max(60.), 36.), Sense::hover());
    ui.painter().rect_filled(rect, 9., SURFACE);
    let mut inner = rect.shrink2(vec2(12., 7.));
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
            .hint_text(RichText::new(hint).color(Color32::from_gray(130)))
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
        9.,
        Stroke::new(1.0_f32, blend(LINE, Color32::from_gray(88), t)),
        StrokeKind::Inside,
    );
    r
}
fn controls(ui: &mut Ui) {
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
fn drag(ui: &mut Ui, w: f32) {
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
impl App {
    pub(crate) fn accent(&self) -> Color32 {
        let [r, g, b] = self.prefs.accent;
        Color32::from_rgb(r, g, b)
    }
    fn cover(&mut self, ui: &mut Ui, url: Option<&str>, size: f32, round: bool) -> Response {
        let (rect, r) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
        if ui.is_rect_visible(rect) {
            let rect = if size == 142. {
                let t = ui.ctx().animate_bool_with_time(
                    r.id.with("zoom"),
                    r.hovered(),
                    if self.prefs.motion { 0.2 } else { 0. },
                );
                rect.expand(t * 1.8)
            } else {
                rect
            };
            let radius = if round {
                size / 2.
            } else {
                9f32.min(size / 4.)
            };
            if let Some(id) = url.and_then(|v| self.art(v)) {
                Image::new((id, rect.size()))
                    .corner_radius(radius)
                    .paint_at(ui, rect);
            } else {
                ui.painter().rect_filled(rect, radius, ACTIVE);
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    MUSIC_NOTES_SIMPLE,
                    font(size * 0.4, false),
                    DIM,
                );
            }
        }
        r
    }
    fn welcome(&mut self, ctx: &Context) {
        CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::from_gray(9)))
            .show(ctx, |ui| self.welcome_content(ctx, ui));
    }
    fn welcome_content(&mut self, ctx: &Context, ui: &mut Ui) {
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), 42.),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.add_space(18.);
                ui.image((self.logo.id(), Vec2::splat(20.)));
                label(ui, "mashiro", 15., true, WHITE);
                drag(ui, ui.available_width() - 162.);
                ui.with_layout(Layout::right_to_left(Align::Center), controls);
            },
        );
        let width = ui.available_width().min(1120.) - 80.;
        let x = ui.available_width() / 2.;
        let y = ui.available_height() / 2.;
        ui.scope_builder(
            UiBuilder::new().max_rect(Rect::from_min_size(
                pos2(x - width / 2., y - 108.),
                vec2((width - 410.).max(1.), 260.),
            )),
            |ui| {
                ui.image((self.logo.id(), Vec2::splat(80.)));
                ui.add_space(20.);
                label(ui, "Привет,", 54., true, WHITE);
                ui.add_space(-12.);
                label(ui, "это mashiro.", 54., true, WHITE);
            },
        );
        ui.scope_builder(
            UiBuilder::new().max_rect(Rect::from_min_size(
                pos2(x + width / 2. - 400., y - 90.),
                vec2(400., 300.),
            )),
            |ui| {
                label(ui, "Войти в mashiro", 32., true, WHITE);
                ui.add_space(22.);
                if self.busy {
                    if self.code.is_empty() {
                        ui.spinner();
                    } else {
                        label(ui, "Введи код на oauth.yandex.ru/device", 15., false, DIM);
                        if btn(ui, &self.code, 400., 54., ACTIVE, WHITE, 24.)
                            .on_hover_text("Скопировать код")
                            .clicked()
                        {
                            ctx.copy_text(self.code.clone())
                        }
                        if pill(ui, "Открыть Яндекс", false) {
                            let _ = webbrowser::open("https://oauth.yandex.ru/device");
                        }
                    }
                    if pill(ui, "Отмена", false) {
                        self.cancel()
                    }
                } else if self.manual {
                    let enter = field(ui, &mut self.token, "OAuth-токен", 400., true).lost_focus()
                        && ui.input(|i| i.key_pressed(Key::Enter));
                    if (btn(ui, "Войти", 400., 48., WHITE, Color32::BLACK, 16.).clicked() || enter)
                        && !self.token.trim().is_empty()
                    {
                        let token = std::mem::take(&mut self.token);
                        self.authenticate(token, true)
                    }
                    if pill(ui, "Назад", false) {
                        self.manual = false;
                        self.token.clear();
                    }
                } else {
                    let sign_in = btn(ui, "", 400., 52., WHITE, Color32::BLACK, 16.);
                    ui.painter().text(
                        sign_in.rect.left_center() + vec2(20., 0.),
                        Align2::LEFT_CENTER,
                        "Войти через Яндекс",
                        font(16., true),
                        Color32::BLACK,
                    );
                    ui.painter().text(
                        sign_in.rect.right_center() - vec2(20., 0.),
                        Align2::RIGHT_CENTER,
                        "›",
                        font(20., true),
                        Color32::BLACK,
                    );
                    if sign_in.clicked() {
                        self.device()
                    }
                    ui.add_space(6.);
                    label(ui, "Для прослушивания нужен Яндекс Плюс.", 14., false, DIM);
                    ui.add_space(18.);
                    ui.horizontal(|ui| {
                        if pill(ui, "Войти с токеном", false) {
                            self.manual = true
                        }
                        if pill(ui, "Локальная музыка", false) {
                            self.offline()
                        }
                    });
                }
                if !self.error.is_empty() {
                    ui.colored_label(Color32::LIGHT_RED, &self.error);
                }
            },
        );
        ui.painter().text(
            pos2(x, ui.max_rect().bottom() - 30.),
            Align2::CENTER_CENTER,
            "mashiro — неофициальный клиент Я.Музыки. ООО «Яндекс» к проекту отношения не имеет.",
            font(12., false),
            DIM,
        );
    }
    fn nav(
        &mut self,
        ui: &mut Ui,
        p: Page,
        ico: &str,
        title: &str,
        cover: Option<&str>,
        count: Option<i64>,
    ) {
        let (r, res) = ui.allocate_exact_size(
            vec2(
                ui.available_width(),
                if count.is_some() { 39. } else { 33. },
            ),
            Sense::click(),
        );
        if !ui.is_rect_visible(r) {
            return;
        }
        let active = self.page == p;
        let opacity = ui.ctx().animate_bool_with_time(
            res.id.with("nav"),
            active || res.hovered(),
            ui.style().animation_time,
        );
        if opacity > 0. {
            ui.painter().rect_filled(
                r,
                9.,
                (if active { ACTIVE } else { SURFACE }).gamma_multiply(opacity),
            );
        }
        let y = r.center().y;
        let mut play_hit = false;
        if let Some(n) = count {
            let area = Rect::from_center_size(pos2(r.left() + 26., y), Vec2::splat(29.));
            if let Some(id) = cover.and_then(|s| self.art(s)) {
                Image::new((id, area.size()))
                    .corner_radius(6.)
                    .paint_at(ui, area)
            } else {
                ui.painter().rect_filled(area, 6., LINE);
            }
            if matches!(p, Page::Playlist(..)) && opacity > 0. && res.hovered() {
                ui.painter()
                    .rect_filled(area, 6., Color32::from_black_alpha(145));
                ui.painter().text(
                    area.center(),
                    Align2::CENTER_CENTER,
                    PLAY_FILL,
                    font(16., false),
                    WHITE,
                );
                play_hit = res
                    .interact_pointer_pos()
                    .is_some_and(|pt| area.contains(pt));
            }
            ui.painter().text(
                pos2(r.right() - 12., y),
                Align2::RIGHT_CENTER,
                n,
                font(11., false),
                DIM,
            );
        } else {
            ui.painter().text(
                pos2(r.left() + 22., y),
                Align2::CENTER_CENTER,
                ico,
                font(17., false),
                if active { self.accent() } else { DIM },
            );
        }
        let mut clip = r;
        clip.max.x -= if count.is_some() { 42. } else { 4. };
        ui.painter()
            .with_clip_rect(clip.intersect(ui.clip_rect()))
            .text(
                pos2(r.left() + if count.is_some() { 50. } else { 42. }, y),
                Align2::LEFT_CENTER,
                title,
                font(13., active),
                if active || count.is_some() {
                    WHITE
                } else {
                    Color32::from_gray(206)
                },
            );
        if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            if let Page::Playlist(owner, kind) = p {
                if play_hit {
                    self.play_playlist(owner, kind);
                    return;
                }
            }
            self.open(p, title)
        }
    }
    fn sidebar(&mut self, ctx: &Context) {
        SidePanel::left("sidebar")
            .exact_width(self.prefs.width)
            .resizable(false)
            .frame(panel().inner_margin(8))
            .show(ctx, |ui| {
                ui.add_space(4.);
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), 42.),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.add_space(8.);
                        ui.image((self.logo.id(), Vec2::splat(24.)));
                        label(ui, "mashiro", 19., true, WHITE);
                        label(ui, "β", 11., false, DIM);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if self.uid != 0 && icon(ui, SLIDERS_HORIZONTAL, "Настройки", DIM)
                            {
                                self.open(Page::Settings, "Настройки")
                            }
                        });
                    },
                );
                ui.add_space(8.);
                ui.spacing_mut().item_spacing.y = 2.;
                ScrollArea::vertical().id_salt("navigation").show(ui, |ui| {
                    for (p, i, t) in [
                        (Page::Home, HOUSE, "Главное"),
                        (Page::Search, MAGNIFYING_GLASS, "Поиск"),
                        (Page::Wave, SLIDERS_HORIZONTAL, "Моя волна"),
                        (Page::Liked, HEART, "Мне нравится"),
                        (Page::Collection, SQUARES_FOUR, "Коллекция"),
                        (Page::Library, FUNNEL, "Поиск в библиотеке"),
                        (Page::Stats, CHART_BAR, "Статистика"),
                        (Page::Local, MUSIC_NOTES_SIMPLE, "Локальная музыка"),
                    ] {
                        if (self.uid == 0 && p == Page::Local)
                            || (self.uid != 0 && (p != Page::Local || self.prefs.show_local))
                        {
                            self.nav(ui, p, i, t, None, None)
                        }
                    }
                    if self.uid == 0 || !self.prefs.show_playlists {
                        return;
                    }
                    ui.add_space(12.);
                    line(ui);
                    ui.add_space(12.);
                    ui.horizontal(|ui| {
                        label(ui, "    П Л Е Й Л И С Т Ы", 10., true, DIM);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            label(ui, format!("{}    ", self.playlists.len()), 11., false, DIM)
                        });
                    });
                    ui.add_space(8.);
                    for i in 0..self.playlists.len() {
                        let p = self.playlists[i].clone();
                        self.nav(
                            ui,
                            Page::Playlist(p.owner_uid.unwrap_or(self.uid), p.kind),
                            "",
                            &p.title,
                            p.cover_url.as_deref().filter(|_| self.prefs.show_covers),
                            Some(p.track_count),
                        );
                    }
                });
            });
    }
    fn header(&mut self, ctx: &Context) {
        TopBottomPanel::top("header")
            .exact_height(64.)
            .frame(panel())
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(14.);
                    if self.uid == 0 || self.back.is_empty() {
                        ui.add_space(12.);
                    } else if icon(ui, CARET_LEFT, "Назад", DIM) {
                        if let Some((p, title, q)) = self.back.pop() {
                            self.query = q;
                            self.load(p, &title)
                        }
                    }
                    let w = (ui.available_width() - 330.).clamp(145., 480.);
                    if self.uid != 0
                        && self.prefs.show_search
                        && field(
                            ui,
                            &mut self.query,
                            "\u{e001}   Найти трек, артиста или альбом",
                            w,
                            false,
                        )
                        .lost_focus()
                        && ui.input(|i| i.key_pressed(Key::Enter))
                    {
                        self.view.by_line = false;
                        self.open(Page::Search, "Поиск");
                    }
                    drag(ui, ui.available_width() - 305.);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        controls(ui);
                        let name: String = self.name.chars().take(14).collect();
                        if self.uid == 0 {
                            if pill(ui, "Войти", false) {
                                self.logout();
                            }
                        } else if pill(ui, &format!("{USER}  {name}"), false) {
                            self.open(Page::Settings, "Настройки")
                        }
                    });
                });
            });
    }
}
fn bar(ui: &mut Ui, w: f32, value: f32, c: Color32) -> Option<f32> {
    bar_impl(ui, w, value, c, false)
}
fn seek_bar(ui: &mut Ui, w: f32, value: f32, c: Color32) -> Option<f32> {
    bar_impl(ui, w, value, c, true)
}
fn bar_impl(ui: &mut Ui, w: f32, value: f32, c: Color32, seek: bool) -> Option<f32> {
    let w = w.max(1.);
    let (r, response) = ui.allocate_exact_size(vec2(w, 16.), Sense::click_and_drag());
    let pointer = response
        .interact_pointer_pos()
        .or_else(|| {
            if response.drag_stopped() {
                ui.input(|i| i.pointer.latest_pos())
            } else {
                None
            }
        })
        .map(|v| ((v.x - r.left()) / w).clamp(0., 1.));
    let f =
        if response.is_pointer_button_down_on() || response.drag_stopped() || response.clicked() {
            pointer.unwrap_or(value)
        } else {
            value
        }
        .clamp(0., 1.);
    let p = pos2(r.left() + w * f, r.center().y);
    let a = pos2(r.left(), p.y);
    ui.painter()
        .line_segment([a, pos2(r.right(), p.y)], (4., Color32::from_gray(52)));
    ui.painter().line_segment([a, p], (4., c));
    ui.painter()
        .circle_filled(p, if response.hovered() { 7. } else { 5. }, c);
    if !seek || response.clicked() || response.drag_stopped() {
        pointer
    } else {
        None
    }
}
impl App {
    fn player_bar(&mut self, ctx: &Context) {
        let a = self.accent();
        let t = self.current().cloned();
        let ms = t.as_ref().and_then(|t| t.duration_ms).unwrap_or_default();
        let pos = self.pos();
        TopBottomPanel::bottom("player")
            .exact_height(self.prefs.player_height)
            .frame(panel())
            .show(ctx, |ui| {
                line(ui);
                let r = ui.max_rect();
                let y = r.center().y + 2.;
                let side = (r.width() * 0.28).clamp(160., 340.);
                let x = r.center().x;
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(Rect::from_min_size(
                            pos2(16., y - 25.),
                            vec2(side - 20., 50.),
                        ))
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| {
                        if let Some(t) = t.as_ref() {
                            let art = self.cover(ui, t.cover_url.as_deref(), 48., false);
                            if art.clicked() {
                                self.fullscreen();
                            }
                            if self.prefs.censor && media::censor_available(&t.id) {
                                art.context_menu(|ui| self.censor_menu(ui, t));
                            }
                            ui.allocate_ui_with_layout(
                                vec2(side - 156., 39.),
                                Layout::top_down(Align::Min),
                                |ui| {
                                    self.links(ui, t, 13., 12.);
                                    if self.prefs.censor_badge
                                        && self.player.stream_label == "FckCensorData"
                                    {
                                        label(ui, "без цензуры", 9., true, a);
                                    }
                                },
                            );
                            if !t.id.starts_with("local:") {
                                let liked = self.liked.contains(&t.id);
                                if icon(
                                    ui,
                                    if liked { HEART_FILL } else { HEART },
                                    "Мне нравится",
                                    if liked { a } else { DIM },
                                ) {
                                    self.rate(t.id.clone(), false)
                                }
                                if icon(ui, THUMBS_DOWN, "Не нравится", DIM) {
                                    self.rate(t.id.clone(), true)
                                }
                            }
                        } else {
                            self.cover(ui, None, 48., false);
                            label(ui, "mashiro", 14., true, DIM)
                        }
                    },
                );
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(Rect::from_min_size(
                            pos2(x - 101., y - 32.),
                            vec2(208., 37.),
                        ))
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 12.;
                        if icon(
                            ui,
                            SHUFFLE,
                            "Перемешать",
                            if self.player.shuffle { a } else { DIM },
                        ) {
                            self.player.shuffle ^= true
                        }
                        if icon(ui, SKIP_BACK_FILL, "Предыдущий", DIM) {
                            self.play(self.player.index.saturating_sub(1))
                        }
                        let s = if self.player.loading {
                            DOTS_THREE
                        } else if self.playing() {
                            PAUSE_FILL
                        } else {
                            PLAY_FILL
                        };
                        if btn(ui, s, 36., 36., a, Color32::BLACK, 19.).clicked() {
                            self.toggle()
                        }
                        if icon(ui, SKIP_FORWARD_FILL, "Следующий", DIM) {
                            self.next(false)
                        }
                        if icon(
                            ui,
                            if self.player.repeat == 2 {
                                REPEAT_ONCE
                            } else {
                                REPEAT
                            },
                            "Повтор",
                            if self.player.repeat > 0 { a } else { DIM },
                        ) {
                            self.player.repeat = (self.player.repeat + 1) % 3
                        }
                    },
                );
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(Rect::from_min_size(
                            pos2(side + 4., y + 11.),
                            vec2((r.width() - side * 2. - 8.).max(1.), 20.),
                        ))
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| {
                        label(ui, clock(pos), 11., false, DIM);
                        if let Some(f) = seek_bar(
                            ui,
                            ui.available_width() - 46.,
                            pos as f32 / ms.max(1) as f32,
                            a,
                        ) {
                            self.seek_to((f * ms as f32) as i64);
                        }
                        label(ui, clock(ms), 11., false, DIM);
                    },
                );
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(Rect::from_min_size(
                            pos2(r.right() - side, y - 24.),
                            vec2(side - 16., 48.),
                        ))
                        .layout(Layout::right_to_left(Align::Center)),
                    |ui| {
                        if let Some(f) = bar(
                            ui,
                            (side - 214.).clamp(26., 82.),
                            if self.player.muted {
                                0.
                            } else {
                                self.prefs.volume
                            },
                            a,
                        ) {
                            self.player.muted = false;
                            self.prefs.volume = f;
                            self.volume();
                        }
                        if icon(
                            ui,
                            if self.player.muted {
                                SPEAKER_SLASH
                            } else {
                                SPEAKER_HIGH
                            },
                            "Звук",
                            DIM,
                        ) {
                            self.player.muted ^= true;
                            self.volume()
                        }
                        if self.uid != 0
                            && icon(ui, QUEUE, "Очередь", if self.view.drawer { a } else { DIM })
                        {
                            self.view.drawer ^= true
                        }
                        if mini_button(ui) {
                            self.switch_mini(ctx)
                        }
                        if self.uid != 0 {
                            self.quality_menu(ui);
                        }
                        if t.is_some_and(|t| !t.id.starts_with("local:"))
                            && icon(
                                ui,
                                MICROPHONE_STAGE,
                                "Текст песни",
                                if self.page == Page::Lyrics { a } else { DIM },
                            )
                        {
                            self.open(Page::Lyrics, "Текст песни")
                        }
                    },
                );
            });
    }
    fn rows(&mut self, ui: &mut Ui) {
        let q = self.filter.trim().to_lowercase();
        let ids: Vec<_> = self
            .content
            .tracks
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                q.is_empty()
                    || format!(
                        "{} {} {}",
                        t.title,
                        artist(t),
                        t.album_title.as_deref().unwrap_or("")
                    )
                    .to_lowercase()
                    .contains(&q)
            })
            .map(|(i, _)| i)
            .collect();
        if ids.is_empty() {
            if !self.loading && self.error.is_empty() {
                label(
                    ui,
                    match self.page {
                        Page::Queue => "Очередь пуста",
                        Page::Local => "Выбери папку с музыкой",
                        Page::Search if self.query.is_empty() => "Введи запрос для поиска",
                        _ => "Нет треков",
                    },
                    14.,
                    false,
                    DIM,
                )
            }
            return;
        }
        let w = ui.available_width();
        if self.page != Page::Search {
            let (r, _) = ui.allocate_exact_size(vec2(w, 20.), Sense::hover());
            for (x, caption) in [
                (9., "#"),
                (88., "Н А З В А Н И Е"),
                (w * 0.57, "А Л Ь Б О М"),
                (w - 52., "В Р Е М Я"),
            ] {
                ui.painter().text(
                    r.left_center() + vec2(x, 0.),
                    Align2::LEFT_CENTER,
                    caption,
                    font(10., true),
                    DIM,
                );
            }
            line(ui);
        }
        let step = 49. + ui.spacing().item_spacing.y;
        let top = ui.next_widget_position().y;
        let start = (((ui.clip_rect().top() - top) / step).floor() as usize).min(ids.len());
        let end = (((ui.clip_rect().bottom() - top) / step).ceil() as usize)
            .min(ids.len())
            .max(start);
        if start > 0 {
            ui.add_space(step * start as f32)
        }
        for k in start..end {
            let i = ids[k];
            let t = self.content.tracks[i].clone();
            let active = if self.page == Page::Queue {
                self.player.index == i
            } else {
                self.current().is_some_and(|p| p.id == t.id)
            };
            let (r, res) = ui.allocate_exact_size(vec2(w, 49.), Sense::click());
            let y = r.center().y;
            let x = r.left();
            let hover = res.hovered();
            let a = self.accent();
            let opacity = ui.ctx().animate_bool_with_time(
                ui.id().with(("track", i)),
                hover || active,
                ui.style().animation_time,
            );
            if opacity > 0. {
                ui.painter().rect_filled(
                    r,
                    8.,
                    (if hover { ACTIVE } else { SURFACE }).gamma_multiply(opacity),
                );
            }
            let txt =
                |dx: f32, dy: f32, width: f32, s: &str, size: f32, heavy: bool, c: Color32| {
                    let mut job = egui::text::LayoutJob::simple_singleline(
                        s.to_owned(),
                        font(size, heavy),
                        c,
                    );
                    job.wrap.max_width = width.max(1.);
                    job.wrap.max_rows = 1;
                    job.wrap.break_anywhere = true;
                    let galley = ui.painter().layout_job(job);
                    ui.painter()
                        .galley(pos2(x + dx, y + dy - galley.size().y / 2.), galley, c);
                };
            let number = (k + 1).to_string();
            txt(
                9.,
                0.,
                32.,
                if active && self.playing() {
                    PAUSE_FILL
                } else if hover {
                    PLAY_FILL
                } else {
                    &number
                },
                12.,
                false,
                if active { a } else { DIM },
            );
            txt(
                88.,
                -9.,
                w * 0.57 - 96.,
                &t.title,
                13.,
                true,
                if active { a } else { WHITE },
            );
            txt(88., 9., w * 0.57 - 96., &artist(&t), 12., false, DIM);
            txt(
                w * 0.57,
                0.,
                w * 0.43 - 90.,
                t.album_title.as_deref().unwrap_or(""),
                12.,
                false,
                DIM,
            );
            txt(
                w - 52.,
                0.,
                52.,
                &clock(t.duration_ms.unwrap_or(0)),
                12.,
                false,
                DIM,
            );
            if self.liked.contains(&t.id) {
                txt(w - 84., 0., 22., HEART_FILL, 15., false, a)
            }
            let art = Rect::from_center_size(pos2(x + 59., y), Vec2::splat(36.));
            if let Some(id) = t.cover_url.as_deref().and_then(|url| self.art(url)) {
                Image::new((id, art.size()))
                    .corner_radius(7.)
                    .paint_at(ui, art)
            } else {
                ui.painter().rect_filled(art, 7., LINE);
                txt(51., 0., 24., MUSIC_NOTES_SIMPLE, 16., false, DIM)
            }
            if res.clicked() {
                if let Some(pt) = res.interact_pointer_pos() {
                    if pt.x >= x + 88. && pt.x < x + w * 0.57 && self.route_text(&t, pt.y < y) {
                        return;
                    }
                }
                if active {
                    self.toggle()
                } else {
                    self.start(i)
                }
            }
            let mut route = None;
            res.on_hover_cursor(CursorIcon::PointingHand)
                .context_menu(|ui| {
                    if ui.button("Добавить в очередь").clicked() {
                        self.player.queue.push(t.clone());
                        if self.page == Page::Queue {
                            self.content.tracks.push(t.clone())
                        }
                        ui.close_menu()
                    }
                    if !t.id.starts_with("local:") {
                        self.censor_menu(ui, &t);
                        if ui
                            .button(if self.liked.contains(&t.id) {
                                "Убрать из любимых"
                            } else {
                                "Мне нравится"
                            })
                            .clicked()
                        {
                            self.rate(t.id.clone(), false);
                            ui.close_menu()
                        }
                        if let Some(ar) = t.artists.first() {
                            if ui.button(&ar.name).clicked() {
                                route = Some((Page::Artist(ar.id.clone()), ar.name.clone()))
                            }
                        }
                        if let Some(id) = &t.album_id {
                            ui.menu_button("Добавить в плейлист", |ui| {
                                let uid = self.uid;
                                for p in self
                                    .playlists
                                    .iter()
                                    .filter(|p| p.owner_uid.unwrap_or(uid) == uid)
                                {
                                    if ui.button(&p.title).clicked() {
                                        let api = self.api.clone();
                                        let track = t.id.clone();
                                        let album = id.clone();
                                        let kind = p.kind;
                                        self.task(
                                            async move {
                                                api.playlist_insert(uid, kind, 0, &track, &album)
                                                    .await
                                            },
                                            move |a, r| {
                                                if a.uid == uid {
                                                    match r {
                                                        Ok(_) => {
                                                            if let Some(p) = a
                                                                .playlists
                                                                .iter_mut()
                                                                .find(|p| p.kind == kind)
                                                            {
                                                                p.track_count += 1;
                                                            }
                                                        }
                                                        Err(e) => a.error = e,
                                                    }
                                                }
                                            },
                                        );
                                        ui.close_menu();
                                    }
                                }
                            });
                            if ui.button("Перейти к альбому").clicked() {
                                route = Some((
                                    Page::Album(id.clone()),
                                    t.album_title.clone().unwrap_or_default(),
                                ))
                            }
                        }
                        if ui.button("Похожие треки").clicked() {
                            route = Some((Page::Similar(t.id.clone()), "Похожие треки".into()))
                        }
                        if route.is_some() {
                            ui.close_menu()
                        }
                    }
                });
            if let Some((p, title)) = route {
                self.open(p, &title);
                return;
            }
        }
        if end < ids.len() {
            ui.add_space(step * (ids.len() - end) as f32)
        }
    }
    fn cards(&mut self, ui: &mut Ui, artists: bool) {
        heading(
            ui,
            if artists {
                "Артисты"
            } else if self.page == Page::Home {
                "Новые релизы"
            } else {
                "Альбомы"
            },
        );
        let mut open = None;
        ScrollArea::horizontal()
            .id_salt(("cards", artists))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for i in 0..if artists {
                        self.content.artists.len()
                    } else {
                        self.content.albums.len()
                    } {
                        let (name, sub, url, page) = if artists {
                            let ar = &self.content.artists[i];
                            (
                                ar.name.clone(),
                                String::new(),
                                ar.cover_url.clone(),
                                Page::Artist(ar.id.clone()),
                            )
                        } else {
                            let al = &self.content.albums[i];
                            (
                                al.title.clone(),
                                al.artist.clone(),
                                al.cover_url.clone(),
                                Page::Album(al.id.clone()),
                            )
                        };
                        ui.allocate_ui_with_layout(
                            vec2(142., if artists { 170. } else { 190. }),
                            Layout::top_down(Align::Min),
                            |ui| {
                                if self
                                    .cover(ui, url.as_deref(), 142., artists)
                                    .on_hover_cursor(CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    open = Some((page, name.clone()))
                                }
                                label(ui, name, 13., true, WHITE);
                                if !artists {
                                    label(ui, sub, 12., false, DIM)
                                }
                            },
                        );
                        ui.add_space(8.);
                    }
                });
            });
        if let Some((p, name)) = open {
            self.open(p, &name)
        }
    }
}
impl App {
    fn wave_options(&mut self, ui: &mut Ui) {
        let accent = self.accent();
        let Some(info) = self.content.station.as_mut() else {
            return;
        };
        heading(ui, "Настроить волну");
        let mut changed = false;
        for (title, options, choice) in [
            ("Настроение", &info.moods, &mut info.mood_energy),
            ("Разнообразие", &info.diversities, &mut info.diversity),
            ("Язык", &info.languages, &mut info.language),
        ] {
            if options.is_empty() {
                continue;
            }
            ui.add_space(8.);
            label(ui, title, 12., false, DIM);
            ui.add_space(3.);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6., 6.);
                for option in options {
                    let selected = choice.as_ref() == Some(&option.value);
                    let width = ui
                        .painter()
                        .layout_no_wrap(option.name.clone(), font(12., false), WHITE)
                        .size()
                        .x
                        + 16.;
                    let resp = btn(
                        ui,
                        &option.name,
                        width,
                        30.,
                        if selected { ACTIVE } else { SURFACE },
                        if selected { WHITE } else { DIM },
                        12.,
                    );
                    if selected {
                        ui.painter().rect_stroke(
                            resp.rect,
                            8.,
                            Stroke::new(1.0_f32, accent),
                            StrokeKind::Inside,
                        );
                    }
                    if resp.clicked() {
                        *choice = Some(option.value.clone());
                        changed = true
                    }
                }
            });
        }
        if changed {
            let (lang, mood, div) = (
                info.language.clone(),
                info.mood_energy.clone(),
                info.diversity.clone(),
            );
            let api = self.api.clone();
            let rev = self.rev;
            let station = self.view.station.clone();
            self.task(
                async move {
                    api.set_station_settings(
                        &station,
                        lang.as_deref(),
                        mood.as_deref(),
                        div.as_deref(),
                    )
                    .await
                },
                move |a, r| {
                    if a.rev == rev {
                        match r {
                            Ok(_) => a.load(Page::Wave, "Моя волна"),
                            Err(e) => a.error = e,
                        }
                    }
                },
            );
        }
    }
    fn wave(&mut self, ui: &mut Ui) {
        let (r, res) = ui.allocate_exact_size(
            vec2(
                ui.available_width(),
                if self.page == Page::Home {
                    (ui.ctx().screen_rect().height() * 0.19).clamp(120., 184.)
                } else {
                    (ui.ctx().screen_rect().height() * 0.36).clamp(220., 370.)
                },
            ),
            Sense::click(),
        );
        self.backdrop(ui, r);
        let zoom = ui.ctx().animate_bool_with_time(
            res.id.with("wave"),
            res.hovered(),
            if self.prefs.motion { 0.3 } else { 0. },
        );
        let scale = if res.is_pointer_button_down_on() {
            0.95
        } else {
            1. + 0.035 * zoom
        };
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            format!(
                "{}   {}",
                if self.playing() && self.player.wave.is_some() {
                    PAUSE_FILL
                } else {
                    PLAY_FILL
                },
                self.station_name()
            ),
            font(
                if self.page == Page::Home {
                    24. * scale
                } else {
                    30. * scale
                },
                true,
            ),
            WHITE,
        );
        if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            if self.page == Page::Wave {
                if self.player.wave.is_some() && self.player.station == self.view.station {
                    self.toggle()
                } else {
                    self.start(0)
                }
            } else {
                self.open(Page::Wave, "Моя волна");
                self.auto_wave = true
            }
        }
    }
    fn content(&mut self, ui: &mut Ui) {
        if self.page == Page::Stats {
            self.statistics(ui);
            return;
        }
        let page = self.page.clone();
        let a = self.accent();
        if self.loading {
            ui.spinner();
        }
        if !self.error.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(Color32::LIGHT_RED, &self.error);
                if icon(ui, X, "Скрыть", DIM) {
                    self.error.clear()
                }
            });
        }
        if matches!(
            page,
            Page::Playlist(..) | Page::Album(_) | Page::Liked | Page::Artist(_) | Page::Track(_)
        ) {
            let url = self.content.cover.clone().or_else(|| {
                self.content
                    .tracks
                    .first()
                    .and_then(|t| t.cover_url.clone())
            });
            ui.horizontal(|ui| {
                let side = if matches!(page, Page::Artist(_)) {
                    let screen = ui.ctx().screen_rect();
                    (screen.width() * 0.22)
                        .min(screen.height() * 0.32)
                        .min(220.)
                } else {
                    156.
                };
                let side = side.min((ui.available_width() * 0.4).max(54.));
                self.cover(ui, url.as_deref(), side, false);
                ui.add_space(14.);
                ui.vertical(|ui| {
                    ui.add_space(15.);
                    let artist_caption = if self.content.genres.is_empty() {
                        "Артист".to_string()
                    } else {
                        format!("Артист  ·  {}", self.content.genres)
                    };
                    label(
                        ui,
                        match page {
                            Page::Album(_) => "А Л Ь Б О М",
                            Page::Artist(_) => artist_caption.as_str(),
                            Page::Track(_) => "Т Р Е К",
                            _ => "П Л Е Й Л И С Т",
                        },
                        11.,
                        false,
                        DIM,
                    );
                    label(
                        ui,
                        &self.content.title,
                        if matches!(page, Page::Artist(_)) {
                            40.
                        } else {
                            30.
                        },
                        true,
                        WHITE,
                    );
                    let minutes = self
                        .content
                        .tracks
                        .iter()
                        .filter_map(|t| t.duration_ms)
                        .sum::<i64>()
                        / 60000;
                    label(
                        ui,
                        if matches!(page, Page::Artist(_) | Page::Track(_)) {
                            self.content.details.clone()
                        } else {
                            format!(
                                "Треков  {}   ·   {} ч {} мин",
                                self.content.tracks.len(),
                                minutes / 60,
                                minutes % 60
                            )
                        },
                        13.,
                        false,
                        DIM,
                    );
                    ui.add_space(9.);
                    ui.horizontal(|ui| {
                        if btn(
                            ui,
                            &format!("{PLAY_FILL}  Слушать"),
                            112.,
                            33.,
                            a,
                            Color32::BLACK,
                            13.,
                        )
                        .clicked()
                        {
                            self.player.shuffle = false;
                            self.start(0)
                        }
                        if !matches!(page, Page::Track(_))
                            && pill(ui, "Перемешать", false)
                            && !self.content.tracks.is_empty()
                        {
                            self.player.shuffle = true;
                            self.start(rand::random::<usize>() % self.content.tracks.len())
                        }
                        if page == Page::Liked && pill(ui, "Не нравится", false) {
                            self.open(Page::Disliked, "Не нравится")
                        }
                    });
                });
            });
            ui.add_space(14.);
            if matches!(page, Page::Track(_)) {
                if let Some(t) = self.content.tracks.first().cloned() {
                    ui.horizontal(|ui| {
                        label(ui, "Артист", 13., false, DIM);
                        for ar in &t.artists {
                            if ui
                                .add(
                                    Label::new(RichText::new(&ar.name).color(a))
                                        .sense(Sense::click()),
                                )
                                .clicked()
                            {
                                self.open(Page::Artist(ar.id.clone()), &ar.name);
                            }
                        }
                        label(ui, clock(t.duration_ms.unwrap_or(0)), 13., false, DIM);
                    });
                }
                return;
            }
        } else if page == Page::Home {
            use chrono::Timelike;
            let greeting = match chrono::Local::now().hour() {
                0..=5 => "доброй ночи",
                6..=11 => "доброе утро",
                12..=17 => "добрый день",
                _ => "добрый вечер",
            };
            ui.horizontal(|ui| {
                label(ui, greeting, 28., true, WHITE);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if pill(ui, "Настроить", false) {
                        self.open(Page::Settings, "Настройки")
                    }
                    if pill(ui, "Поиск", false) {
                        self.open(Page::Search, "Поиск")
                    }
                    if pill(ui, "Коллекция", false) {
                        self.open(Page::Collection, "Коллекция")
                    }
                });
            });
            ui.add_space(12.);
        } else if page == Page::Search {
            ui.horizontal(|ui| {
                label(ui, "Поиск", 28., true, WHITE);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    for (by_line, name) in [(true, "По строке"), (false, "В каталоге")]
                    {
                        if pill(ui, name, self.view.by_line == by_line)
                            && self.view.by_line != by_line
                        {
                            self.view.by_line = by_line;
                            self.query.clear();
                            self.load(Page::Search, "Поиск");
                        }
                    }
                });
            });
            ui.add_space(14.);
        } else if page != Page::Wave {
            label(ui, &self.content.title, 28., true, WHITE);
            ui.add_space(14.);
        }
        if page != self.page {
            return;
        }
        match page {
            Page::Settings | Page::Stats => return,
            Page::Lyrics => return,
            Page::Home => {
                if self.current().is_some() && ui.available_width() > 648. {
                    ui.horizontal(|ui| self.feature(ui));
                } else {
                    self.wave(ui)
                }
                ui.add_space(12.);
                line(ui);
                if !self.playlists.is_empty() {
                    heading(ui, "Плейлисты");
                    self.playlist_cards(ui)
                }
                let mut seen = HashSet::new();
                let recent: Vec<_> = self
                    .prefs
                    .stats
                    .iter()
                    .enumerate()
                    .rev()
                    .filter(|(_, e)| e.seconds >= 20. && seen.insert(&e.id))
                    .take(5)
                    .map(|(i, _)| i)
                    .collect();
                if !recent.is_empty() {
                    heading(ui, "Недавно слушали");
                    for (k, i) in recent.into_iter().enumerate() {
                        self.stat_row(ui, i, &(k + 1).to_string(), None);
                    }
                }
                if !self.content.albums.is_empty() {
                    self.cards(ui, false)
                }
                ui.add_space(18.);
                self.neuro_cards(ui);
                ui.add_space(32.);
                line(ui);
                ui.add_space(16.);
                label(
                    ui,
                    "mashiro  ·  Нативная версия в разработке",
                    13.,
                    true,
                    DIM,
                );
                label(
                    ui,
                    "Интерфейс и функции будут дорабатываться.",
                    12.,
                    false,
                    DIM,
                );
                ui.add_space(18.);
                return;
            }
            Page::Wave => {
                self.wave_page(ui);
                return;
            }
            Page::Collection => {
                heading(ui, "Плейлисты");
                if self.uid > 0 {
                    if pill(ui, "+  Создать плейлист", false) {
                        self.view.create = true;
                        self.new_list.clear();
                        self.view.public = false;
                    }
                    ui.add_space(12.);
                }
                self.playlist_cards(ui);
                if !self.content.artists.is_empty() {
                    self.cards(ui, true)
                }
                if !self.content.albums.is_empty() {
                    self.cards(ui, false)
                }
                return;
            }
            Page::Local => {
                ui.horizontal(|ui| {
                    if pill(ui, &format!("{FOLDER_OPEN}   Выбрать папку"), false) {
                        if let Some(path) = rfd::FileDialog::new().pick_folder() {
                            self.scan(path.to_string_lossy().into_owned());
                        }
                    }
                    if !self.prefs.folder.is_empty() {
                        if pill(ui, "Обновить", false) {
                            self.scan(self.prefs.folder.clone())
                        }
                        label(ui, &self.prefs.folder, 12., false, DIM);
                    }
                });
                ui.add_space(12.);
            }
            Page::Search => {
                let hint = if self.view.by_line {
                    "Вспомни несколько слов из песни"
                } else {
                    "Треки, артисты, альбомы"
                };
                egui::Frame::new()
                    .fill(SURFACE)
                    .corner_radius(9.)
                    .inner_margin(Margin::symmetric(12, 3))
                    .stroke((
                        1.,
                        if self.query.is_empty() {
                            LINE
                        } else {
                            a.gamma_multiply(0.5)
                        },
                    ))
                    .show(ui, |ui| {
                        ui.allocate_ui_with_layout(
                            vec2(ui.available_width(), 34.),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                label(ui, MAGNIFYING_GLASS, 17., false, a);
                                let submit = ui
                                    .add(
                                        TextEdit::singleline(&mut self.query)
                                            .frame(false)
                                            .vertical_align(Align::Center)
                                            .margin(Margin::symmetric(0, 7))
                                            .hint_text(hint)
                                            .font(font(13., false))
                                            .desired_width((ui.available_width() - 122.).max(60.)),
                                    )
                                    .lost_focus()
                                    && ui.input(|i| i.key_pressed(Key::Enter));
                                if btn(ui, "Найти", 68., 32., SURFACE, a, 13.).clicked() || submit
                                {
                                    self.open(Page::Search, "Поиск")
                                }
                                if icon(ui, X, "Очистить", DIM) {
                                    self.query.clear();
                                    self.load(Page::Search, "Поиск")
                                }
                            },
                        );
                    });
                ui.add_space(18.);
                if self.view.by_line {
                    label(ui, "Поиск по текстам Genius и NetEase", 12., false, DIM);
                    let mut next = None;
                    for hit in &self.content.hits {
                        ui.add_space(14.);
                        if ui
                            .add(
                                Label::new(
                                    RichText::new(format!("{}   ·   {}", hit.title, hit.artist))
                                        .font(font(15., true)),
                                )
                                .sense(Sense::click()),
                            )
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .clicked()
                        {
                            next = Some(format!("{} {}", hit.artist, hit.title))
                        }
                        label(
                            ui,
                            format!("{}    ·    {}", hit.fragment, hit.source),
                            13.,
                            false,
                            DIM,
                        );
                        line(ui);
                    }
                    if let Some(q) = next {
                        self.query = q;
                        self.view.by_line = false;
                        self.load(Page::Search, "Поиск");
                    }
                    return;
                }
                ui.horizontal(|ui| {
                    for (i, (title, n)) in [
                        ("Все", 0),
                        ("Треки", self.content.tracks.len()),
                        ("Артисты", self.content.artists.len()),
                        ("Альбомы", self.content.albums.len()),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let name = if i == 0 {
                            title.to_string()
                        } else {
                            format!("{title}   {n}")
                        };
                        let r = ui
                            .add(
                                Label::new(
                                    RichText::new(name)
                                        .font(font(13., self.tab == i))
                                        .color(if self.tab == i { WHITE } else { DIM }),
                                )
                                .sense(Sense::click()),
                            )
                            .on_hover_cursor(CursorIcon::PointingHand);
                        if r.clicked() {
                            self.tab = i
                        }
                        if self.tab == i {
                            ui.painter().line_segment(
                                [
                                    r.rect.left_bottom() + vec2(0., 10.),
                                    r.rect.right_bottom() + vec2(0., 10.),
                                ],
                                (2., a),
                            );
                        }
                        ui.add_space(14.);
                    }
                });
                ui.add_space(6.);
                line(ui);
                if self.tab == 0 || self.tab == 1 {
                    heading(ui, "Треки");
                    if self.tab == 0 && self.content.tracks.len() > 5 {
                        ui.allocate_ui(vec2(ui.available_width(), 300.), |ui| {
                            ScrollArea::vertical()
                                .max_height(300.)
                                .id_salt("top")
                                .show(ui, |ui| self.rows(ui));
                        });
                    } else {
                        self.rows(ui)
                    }
                }
                if (self.tab == 0 || self.tab == 2) && !self.content.artists.is_empty() {
                    self.cards(ui, true)
                }
                if (self.tab == 0 || self.tab == 3) && !self.content.albums.is_empty() {
                    self.cards(ui, false)
                }
                return;
            }
            _ => {}
        }
        if page != self.page {
            return;
        }
        if matches!(page, Page::Artist(_)) {
            ui.horizontal(|ui| {
                for (id, title) in ["Треки", "Альбомы", "Об артисте"].iter().enumerate()
                {
                    if (id == 1 && self.content.albums.is_empty())
                        || (id == 2 && self.content.bio.is_empty())
                    {
                        continue;
                    }
                    if pill(ui, title, self.tab == id) {
                        self.tab = id;
                    }
                }
            });
            if self.tab == 1 {
                self.cards(ui, false);
                return;
            }
            if self.tab == 2 {
                ui.add_space(18.);
                ui.add(Label::new(RichText::new(&self.content.bio).size(14.)).wrap());
                return;
            }
            ui.add_space(12.);
        }
        if !matches!(page, Page::Wave | Page::Queue) {
            field(
                ui,
                &mut self.filter,
                "Поиск по трекам",
                ui.available_width().min(368.),
                false,
            );
            ui.add_space(12.);
        }

        self.rows(ui);
        if matches!(page, Page::Artist(_)) && !self.content.albums.is_empty() {
            self.cards(ui, false);
        }
    }
    fn censor_menu(&mut self, ui: &mut Ui, t: &TrackDto) {
        if self.prefs.censor && media::censor_available(&t.id) {
            let key = t.id.split(':').next().unwrap_or(&t.id);
            let original = self.prefs.censor_original.contains(key);
            if ui
                .selectable_label(original, "Версия Яндекс Музыки")
                .clicked()
            {
                self.set_censor_original(&t.id, true);
                ui.close_menu();
            }
            if ui
                .selectable_label(!original, "Без цензуры · FckCensor")
                .clicked()
            {
                self.set_censor_original(&t.id, false);
                ui.close_menu();
            }
            ui.separator();
        }
    }
    fn playlist_cards(&mut self, ui: &mut Ui) {
        ScrollArea::horizontal()
            .id_salt("playlists")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for i in 0..self.playlists.len() {
                        let p = self.playlists[i].clone();
                        ui.allocate_ui_with_layout(
                            vec2(142., 173.),
                            Layout::top_down(Align::Min),
                            |ui| {
                                let art = self
                                    .cover(ui, p.cover_url.as_deref(), 142., false)
                                    .on_hover_cursor(CursorIcon::PointingHand);
                                let title = ui
                                    .add(
                                        Label::new(
                                            RichText::new(&p.title)
                                                .font(font(13., true))
                                                .color(WHITE),
                                        )
                                        .truncate()
                                        .sense(Sense::click()),
                                    )
                                    .on_hover_cursor(CursorIcon::PointingHand);
                                let center = art.rect.right_bottom() - vec2(27., 27.);
                                let play = Rect::from_center_size(center, Vec2::splat(42.));
                                let fade = ui.ctx().animate_bool_with_time(
                                    art.id.with("playlist-play"),
                                    art.hovered() || title.hovered(),
                                    ui.style().animation_time,
                                );
                                if fade > 0.001 {
                                    ui.painter().circle_filled(
                                        center,
                                        21.,
                                        self.accent().gamma_multiply(fade),
                                    );
                                    ui.painter().text(
                                        center,
                                        Align2::CENTER_CENTER,
                                        PLAY_FILL,
                                        font(20., false),
                                        Color32::BLACK.gamma_multiply(fade),
                                    );
                                }
                                if art.clicked() || title.clicked() {
                                    let owner = p.owner_uid.unwrap_or(self.uid);
                                    if art
                                        .interact_pointer_pos()
                                        .is_some_and(|pt| play.contains(pt))
                                    {
                                        self.play_playlist(owner, p.kind);
                                    } else {
                                        self.open(Page::Playlist(owner, p.kind), &p.title);
                                    }
                                }
                            },
                        );
                        ui.add_space(8.);
                    }
                });
            });
    }
}
impl App {
    fn draw(&mut self, ctx: &Context) {
        while let Ok(f) = self.rx.try_recv() {
            f(self)
        }
        #[cfg(windows)]
        let capturing_global = self.capture_global_key(ctx);
        #[cfg(not(windows))]
        let capturing_global = false;
        if self.view.font != self.prefs.app_font || self.view.lyric_font != self.prefs.text.custom {
            self.view.font = self.prefs.app_font;
            self.view.lyric_font = self.prefs.text.custom.clone();
            install_fonts(ctx, self.view.font, &self.view.lyric_font);
        }
        if self.page != Page::Lyrics || self.view.full_size.is_some() {
            self.view.artwork = Default::default();
            self.view.lyrics_options = false;
        }
        resize_window(ctx);
        self.tick_stats(ctx);
        let duration = if self.prefs.motion { 0.15 } else { 0.0 };
        if ctx.style().animation_time != duration {
            ctx.style_mut(|s| s.animation_time = duration)
        }

        if self.login {
            self.welcome(ctx);
            return;
        }
        if self.player.sink.as_ref().is_some_and(|s| s.empty()) {
            self.player.sink = None;
            if self.prefs.autoplay {
                self.next(true)
            }
        }
        if self.playing() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        if self.prefs.shortcuts
            && !capturing_global
            && !self.view.create
            && !ctx
                .memory(|m| m.focused())
                .is_some_and(|id| TextEdit::load_state(ctx, id).is_some())
        {
            self.shortcuts(ctx);
        }
        if ctx.input(|i| i.viewport().minimized.unwrap_or(false)) {
            return;
        }
        if self.view.full_size.is_none()
            && ctx.screen_rect().width() < 600.
            && ctx.input(|i| !i.viewport().minimized.unwrap_or(false))
        {
            ctx.request_repaint_after(Duration::from_millis(40));
            return;
        }
        if self.view.full_size.is_some() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.switch_mini(ctx)
            } else {
                self.mini(ctx)
            }
            return;
        }
        if !capturing_global && ctx.input(|i| i.key_pressed(Key::Escape)) && !self.view.create {
            if self.view.drawer && !matches!(self.page, Page::Settings | Page::Lyrics) {
                self.view.drawer = false;
                return;
            }
            if self.view.fullscreen && !self.view.lyrics_options {
                self.fullscreen();
                return;
            }
            if self.page == Page::Lyrics && self.view.lyrics_options {
                self.view.lyrics_options = false;
                self.save_prefs();
                return;
            }
            if self.page == Page::Settings {
                self.close_settings();
                return;
            }
            if let Some((page, title, q)) = self.back.pop() {
                self.query = q;
                self.load(page, &title)
            }
        }
        if self.page == Page::Settings {
            self.settings(ctx);
            return;
        }
        if self.page == Page::Lyrics {
            self.lyrics_screen(ctx);
            return;
        }
        self.player_bar(ctx);
        self.sidebar(ctx);
        self.header(ctx);
        self.overlays(ctx);
        CentralPanel::default().frame(panel()).show(ctx, |ui| {
            line(ui);
            ScrollArea::vertical()
                .id_salt(("main", self.rev))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    panel()
                        .inner_margin(Margin::symmetric(self.prefs.padding as i8, 22))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            let fade = self.transition(0.18);
                            ui.multiply_opacity(fade);
                            ui.add_space((1. - fade) * 5.);
                            self.content(ui);
                        });
                });
        });
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        #[cfg(windows)]
        self.sync_keys();
        self.draw(ctx)
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.save_prefs()
    }
}

fn resize_window(ctx: &Context) {
    if ctx.input(|i| i.viewport().maximized.unwrap_or_default()) {
        return;
    }
    let Some(point) = ctx.pointer_hover_pos() else {
        return;
    };
    let r = ctx.screen_rect().shrink(5.);
    use egui::ResizeDirection::*;
    let direction = match (
        point.x < r.left(),
        point.x > r.right(),
        point.y < r.top(),
        point.y > r.bottom(),
    ) {
        (true, _, true, _) => NorthWest,
        (true, _, _, true) => SouthWest,
        (_, true, true, _) => NorthEast,
        (_, true, _, true) => SouthEast,
        (true, _, _, _) => West,
        (_, true, _, _) => East,
        (_, _, true, _) => North,
        (_, _, _, true) => South,
        _ => return,
    };
    ctx.set_cursor_icon(match direction {
        East | West => CursorIcon::ResizeHorizontal,
        North | South => CursorIcon::ResizeVertical,
        NorthWest | SouthEast => CursorIcon::ResizeNwSe,
        _ => CursorIcon::ResizeNeSw,
    });
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn header_search_keeps_compact_geometry() {
        let ctx = Context::default();
        style(&ctx);
        let mut query = "test".to_owned();
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 640.))),
                ..Default::default()
            },
            |ctx| {
                TopBottomPanel::top("header-test")
                    .exact_height(64.)
                    .frame(panel())
                    .show(ctx, |ui| {
                        ui.horizontal_centered(|ui| {
                            let r = field(ui, &mut query, "\u{e001}   Поиск", 480., false);
                            assert!(r.rect.height() <= 36.);
                            assert!((r.rect.center().y - 32.).abs() <= 3.);
                        });
                    });
            },
        );
    }
    #[test]
    fn home_shelves_render_at_narrow_and_wide_widths() {
        let ctx = Context::default();
        style(&ctx);
        let (tx, rx) = mpsc::channel();
        let logo = ctx.load_texture(
            "logo",
            pixels(image::load_from_memory(include_bytes!("../icon.png")).unwrap()),
            Default::default(),
        );
        let mut app = App::from_prefs(ctx.clone(), Prefs::default(), logo, tx, rx);
        app.content.neuro = (0..5)
            .map(|i| NeuroItemDto {
                id: i.to_string(),
                title: "Нейромузыка".into(),
                cover_url: None,
                color: Some("#445566".into()),
                text_color: Some("#ffffff".into()),
            })
            .collect();
        app.playlists = (0..5)
            .map(|i| PlaylistDto {
                kind: i,
                title: "Плейлист".into(),
                track_count: 12,
                cover_url: None,
                owner_uid: Some(1),
            })
            .collect();
        for width in [240., 360., 900.] {
            let result = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 420.))),
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        app.playlist_cards(ui);
                        app.neuro_cards(ui);
                    });
                },
            );
            assert!(!result.shapes.is_empty());
        }
    }
    #[test]
    fn screens_render_without_credentials_or_web_runtime() {
        let ctx = Context::default();
        style(&ctx);
        let (tx, rx) = mpsc::channel();
        let logo = ctx.load_texture(
            "logo",
            pixels(image::load_from_memory(include_bytes!("../icon.png")).unwrap()),
            Default::default(),
        );
        let mut app = App::from_prefs(ctx.clone(), Prefs::default(), logo, tx, rx);
        for width in [600., 880., 1200.] {
            for page in [
                None,
                Some(Page::Home),
                Some(Page::Search),
                Some(Page::Collection),
                Some(Page::Queue),
                Some(Page::Artist("1".into())),
                Some(Page::Track("1".into())),
                Some(Page::Liked),
                Some(Page::Local),
                Some(Page::Stats),
                Some(Page::Wave),
                Some(Page::Lyrics),
                Some(Page::Settings),
            ] {
                app.view.drawer = width == 880.;
                app.view.create = page == Some(Page::Collection);
                app.prefs.width = 284.;
                app.prefs.padding = 56.;
                app.login = page.is_none();
                app.page = page.unwrap_or_default();
                app.content.tracks = vec![
                    TrackDto {
                        title: "Проверка".into(),
                        ..Default::default()
                    };
                    50
                ];
                app.player.queue = app.content.tracks.clone();
                app.view.lyrics_options = app.page == Page::Lyrics;
                let out = ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 640.))),
                        ..Default::default()
                    },
                    |c| app.draw(c),
                );
                assert!(!out.shapes.is_empty());
            }
        }
        app.view.full_size = Some(vec2(1200., 760.));
        app.page = Page::Home;
        let frame = |size: Vec2| RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            ..Default::default()
        };
        let _ = ctx.run(frame(vec2(350., 140.)), |c| app.draw(c));
        app.view.full_size = None;
        let _ = ctx.run(frame(vec2(350., 140.)), |c| app.draw(c));
        for section in 0..12 {
            app.page = Page::Settings;
            app.view.section = section;
            let _ = ctx.run(frame(vec2(880., 560.)), |c| app.draw(c));
        }
        app.uid = 1; // Simulated signed-in navigation, no network requested.
        app.page = Page::Home;
        app.view.drawer = false;
        let mut keys = frame(vec2(1200., 760.));
        for key in [Key::Q, Key::R, Key::S, Key::M] {
            keys.events.push(Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            });
        }
        let _ = ctx.run(keys, |c| app.draw(c));
        assert!(app.view.drawer && app.player.shuffle && app.player.muted);
        assert_eq!(app.player.repeat, 1);
        app.uid = 0;
        app.page = Page::Local;
        app.open(Page::Search, "Поиск");
        assert_eq!(app.page, Page::Local);
        app.load(Page::Settings, "Настройки");
        assert_eq!(app.page, Page::Local);
        app.open(Page::Lyrics, "Текст песни");
        assert_eq!(app.page, Page::Lyrics);
        assert!(app.error.is_empty());
    }
}

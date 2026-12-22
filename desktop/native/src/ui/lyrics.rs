use super::settings::switch;
use super::*;
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct LyricsStyle {
    pub provider: usize,
    translate: bool,
    target: usize,
    mode: usize,
    pub backdrop: usize,
    pub animated: bool,
    pub blur: f32,
    pub opacity: f32,
    align: usize,
    highlight: usize,
    face: usize,
    pub custom: String,
    height: f32,
    weight: f32,
    inactive: f32,
    line_blur: f32,
    show_art: bool,
    glow: bool,
    motion: bool,
    credits: bool,
    origin: bool,
    viz: bool,
    line_effect: usize,
    words: bool,
    word_effect: usize,
}
impl Default for LyricsStyle {
    fn default() -> Self {
        Self {
            provider: 0,
            translate: false,
            target: 0,
            mode: 0,
            backdrop: 0,
            animated: true,
            blur: 38.,
            opacity: 20.,
            align: 0,
            highlight: 0,
            face: 0,
            custom: String::new(),
            height: 1.18,
            weight: 700.,
            inactive: 32.,
            line_blur: 0.,
            show_art: true,
            glow: false,
            motion: true,
            credits: true,
            origin: true,
            viz: true,
            line_effect: 0,
            words: true,
            word_effect: 0,
        }
    }
}

fn choices(ui: &mut Ui, title: &str, selected: &mut usize, items: &[&str]) {
    if ui.available_width() > 480. {
        ui.horizontal(|ui| {
            ui.set_height(46.);
            label(ui, title, 13., true, WHITE);
            ui.add_space((ui.available_width() - 314.).max(0.));
            ui.allocate_ui_with_layout(vec2(308., 29.), Layout::top_down(Align::Min), |ui| {
                choice_buttons(ui, selected, items)
            });
        });
    } else {
        label(ui, title, 11.5, false, DIM);
        choice_buttons(ui, selected, items);
    }
}
fn choice_buttons(ui: &mut Ui, selected: &mut usize, items: &[&str]) {
    let w = (ui.available_width() - 3. * (items.len() - 1) as f32) / items.len() as f32;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.;
        for (i, name) in items.iter().enumerate() {
            let (bg, fg) = if *selected == i {
                (Color32::from_gray(61), WHITE)
            } else {
                (Color32::from_gray(32), DIM)
            };
            if btn(ui, name, w, 29., bg, fg, 11.5).clicked() {
                *selected = i;
            }
        }
    });
    ui.add_space(5.);
}
fn range(ui: &mut Ui, title: &str, value: &mut f32, lo: f32, hi: f32, step: f64, suffix: &str) {
    let number = if step < 1. {
        format!("{value:.2}{suffix}")
    } else {
        format!("{value:.0}{suffix}")
    };
    let slider = |ui: &mut Ui| {
        ui.spacing_mut().slider_width = ui.available_width();
        ui.visuals_mut().widgets.inactive.bg_fill = Color32::from_gray(54);
        ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
        ui.visuals_mut().widgets.noninteractive.bg_fill = Color32::from_gray(54);
        ui.add(
            Slider::new(value, lo..=hi)
                .step_by(step)
                .show_value(false)
                .trailing_fill(true),
        );
    };
    if ui.available_width() > 480. {
        ui.horizontal(|ui| {
            ui.set_height(46.);
            label(ui, title, 13., true, WHITE);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.allocate_ui_with_layout(
                    vec2(240., 20.),
                    Layout::left_to_right(Align::Center),
                    slider,
                );
                label(ui, number, 12., false, DIM);
            });
        });
    } else {
        ui.horizontal(|ui| {
            label(ui, title, 12., false, DIM);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                label(ui, number, 12., true, WHITE)
            });
        });
        ui.scope(slider);
    }
}
pub(super) fn options(ui: &mut Ui, p: &mut Prefs, a: Color32, track: Option<&str>) {
    ui.visuals_mut().selection.bg_fill = a;
    ui.horizontal(|ui| {
        label(ui, "Вид текста", 13., true, WHITE);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if btn(ui, "Сбросить", 78., 27., Color32::TRANSPARENT, DIM, 11.).clicked() {
                p.text = Default::default();
                p.lyrics_size = 36.;
                p.lyrics_follow = true;
            }
        });
    });
    if let Some(id) = track {
        let mut delay = p.delays.get(id).copied().unwrap_or(0);
        label(ui, "Тайминг этой песни", 12., false, DIM);
        ui.horizontal(|ui| {
            if pill(ui, "Раньше", false) {
                delay -= 100;
            }
            if btn(
                ui,
                &format!("{:+.1} с", delay as f32 / 1000.),
                70.,
                32.,
                ACTIVE,
                WHITE,
                12.,
            )
            .on_hover_text("Обнулить")
            .clicked()
            {
                delay = 0;
            }
            if pill(ui, "Позже", false) {
                delay += 100;
            }
        });
        if delay == 0 {
            p.delays.remove(id);
        } else {
            p.delays.insert(id.to_owned(), delay.clamp(-30000, 30000));
        }
    }
    let s = &mut p.text;
    ui.add_space(6.);
    ui.horizontal_wrapped(|ui| {
        label(ui, "Источник текста", 12., true, DIM);
        let items = ["Авто", "Яндекс Музыка", "LRCLIB", "NetEase", "Lyrics.ovh"];
        let r = btn(
            ui,
            "",
            ui.available_width().clamp(144., 212.),
            33.,
            ACTIVE,
            WHITE,
            13.,
        );
        ui.painter().text(
            r.rect.left_center() + vec2(10., 0.),
            Align2::LEFT_CENTER,
            items[s.provider.min(4)],
            font(13., false),
            WHITE,
        );
        let c = r.rect.right_center() - vec2(13., 0.);
        ui.painter()
            .line_segment([c + vec2(-4., -2.), c + vec2(0., 2.)], (1.5, DIM));
        ui.painter()
            .line_segment([c + vec2(0., 2.), c + vec2(4., -2.)], (1.5, DIM));
        let id = r.id.with("source");
        if r.clicked() {
            ui.memory_mut(|m| m.toggle_popup(id));
        }
        egui::popup::popup_below_widget(ui, id, &r, egui::PopupCloseBehavior::CloseOnClick, |ui| {
            for (i, name) in items.into_iter().enumerate() {
                let selected = s.provider == i;
                let row = btn(
                    ui,
                    "",
                    r.rect.width(),
                    32.,
                    if selected {
                        ACTIVE
                    } else {
                        Color32::TRANSPARENT
                    },
                    WHITE,
                    13.,
                );
                ui.painter().text(
                    row.rect.left_center() + vec2(10., 0.),
                    Align2::LEFT_CENTER,
                    name,
                    font(13., false),
                    WHITE,
                );
                if selected {
                    ui.painter().text(
                        row.rect.right_center() - vec2(10., 0.),
                        Align2::RIGHT_CENTER,
                        CHECK,
                        font(14., false),
                        a,
                    );
                }
                if row.clicked() {
                    s.provider = i;
                    ui.memory_mut(|m| m.close_popup());
                }
            }
        });
    });
    ui.add_space(10.);
    let wide = ui.available_width() > 480.;
    let card = if wide {
        egui::Frame::new()
            .fill(SURFACE)
            .corner_radius(12.)
            .inner_margin(Margin::symmetric(20, 16))
    } else {
        egui::Frame::new()
    };
    card.show(ui, |ui| {
        label(ui, "ШРИФТ И СТРОКИ", 10.5, true, DIM);
        ui.add_space(5.);
        choices(
            ui,
            "Шрифт",
            &mut s.face,
            &["Гротеск", "Антиква", "Моно", "Свой"],
        );
        if s.face == 3 {
            if pill(ui, "Выбрать шрифт", false) {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Шрифт", &["ttf", "otf"])
                    .pick_file()
                {
                    if std::fs::read(&path)
                        .ok()
                        .and_then(|b| ab_glyph::FontArc::try_from_vec(b).ok())
                        .is_some()
                    {
                        s.custom = path.to_string_lossy().to_string();
                    }
                }
            }
            label(
                ui,
                std::path::Path::new(&s.custom)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy(),
                12.,
                false,
                DIM,
            );
        }
        choices(
            ui,
            "Выравнивание",
            &mut s.align,
            &["Слева", "По центру", "Справа"],
        );
        choices(
            ui,
            "Активная строка",
            &mut s.highlight,
            &["Белая", "Акцент", "Караоке"],
        );
        if s.highlight == 2 {
            let mut mode = s.words as usize;
            choices(ui, "Подсветка", &mut mode, &["Вся строка", "По словам"]);
            s.words = mode == 1;
            choices(
                ui,
                "Анимация строки",
                &mut s.line_effect,
                &["Пружина", "Сдвиг", "Плавно"],
            );
            if s.words {
                choices(
                    ui,
                    "Анимация слов",
                    &mut s.word_effect,
                    &["Падение", "Волна"],
                );
            }
        }
        range(ui, "Размер строк", &mut p.lyrics_size, 18., 72., 1., " px");
        range(ui, "Между строками", &mut s.height, 1., 1.8, 0.02, "");
        range(ui, "Жирность", &mut s.weight, 400., 900., 50., "");
        range(
            ui,
            "Яркость остальных строк",
            &mut s.inactive,
            8.,
            70.,
            1.,
            "%",
        );
        range(ui, "Размытие строк", &mut s.line_blur, 0., 8., 0.5, " px");
    });
    ui.add_space(10.);
    card.show(ui, |ui| {
        label(ui, "ФОН И ЭФФЕКТЫ", 10.5, true, DIM);
        ui.add_space(5.);
        choices(
            ui,
            "Фон панели",
            &mut s.backdrop,
            &["Обложка", "Градиент", "Без фона"],
        );
        if s.backdrop == 0 {
            range(ui, "Размытие фона", &mut s.blur, 0., 90., 1., " px");
        }
        if s.backdrop != 2 {
            range(ui, "Яркость фона", &mut s.opacity, 0., 100., 1., "%");
        }
        for (title, value) in [
            ("Анимированные обложки", &mut s.animated),
            ("Большая обложка", &mut s.show_art),
            ("Свечение активной строки", &mut s.glow),
            ("Анимация строк", &mut s.motion),
            ("Автопрокрутка", &mut p.lyrics_follow),
            ("Визуализатор на весь экран", &mut s.viz),
            ("Участники записи", &mut s.credits),
            ("Подпись «Источник»", &mut s.origin),
        ] {
            ui.horizontal(|ui| {
                if wide {
                    ui.set_height(46.);
                }
                label(ui, title, 12.5, wide, WHITE);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    switch(ui, value, a)
                });
            });
            ui.add_space(4.);
        }
    });
    ui.add_space(10.);
    card.show(ui, |ui| {
        ui.horizontal(|ui| {
            label(ui, "Переводить текст", 13., true, WHITE);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                switch(ui, &mut s.translate, a)
            });
        });
        ui.label(
            RichText::new("При включении текст отправляется в Google Translate.")
                .size(11.5)
                .color(DIM),
        );
        if s.translate {
            choices(
                ui,
                "Как показывать",
                &mut s.mode,
                &["Под строкой", "Вместо оригинала"],
            );
            choices(
                ui,
                "Язык перевода",
                &mut s.target,
                &["Русский", "English", "Українська"],
            );
        }
    });
}

fn active_line(lines: &[LyricsLineDto], pos: i64) -> Option<usize> {
    lines.partition_point(|l| l.time_ms <= pos).checked_sub(1)
}

fn ease(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    if t <= 0. || t >= 1. {
        return t;
    }
    let curve = |p: f32, a: f32, b: f32| {
        3. * (1. - p).powi(2) * p * a + 3. * (1. - p) * p * p * b + p.powi(3)
    };
    let (mut lo, mut hi) = (0., 1.);
    for _ in 0..12 {
        let mid = (lo + hi) * 0.5;
        if curve(mid, x1, x2) < t {
            lo = mid
        } else {
            hi = mid
        }
    }
    curve((lo + hi) * 0.5, y1, y2)
}
fn draw_line(
    ui: &mut Ui,
    style: &LyricsStyle,
    text: &str,
    size: f32,
    distance: usize,
    progress: f32,
    accent: Color32,
    synced: bool,
    motion: bool,
) -> Response {
    let on = distance == 0;
    let karaoke = style.highlight == 2;
    let effect = if karaoke { style.line_effect } else { 3 };
    let duration = match effect {
        0 => 0.54,
        1 => 0.38,
        2 => 0.36,
        _ => 0.42,
    };
    let strength = ui.ctx().animate_bool_with_time(
        ui.next_auto_id().with("active"),
        on,
        if motion { duration } else { 0. },
    );
    let t = match effect {
        0 => ease(strength, 0.22, 1.45, 0.36, 1.),
        2 => ease(strength, 0.42, 0., 0.58, 1.),
        _ => ease(strength, 0., 0., 0.58, 1.),
    };
    let scale = 1.; // Stable glyph metrics and row height during transitions.
    let align = match style.align {
        1 => Align::Center,
        2 => Align::Max,
        _ => Align::Min,
    };
    let family = match style.face {
        1 => FontFamily::Name("serif".into()),
        2 => FontFamily::Name("jetbrains".into()),
        3 => FontFamily::Name("custom".into()),
        _ => font(size, style.weight >= 600.).family,
    };
    let width = ui.available_width();
    let layout = |scale: f32| {
        let mut job = egui::text::LayoutJob::simple(
            text.to_owned(),
            FontId::new(size * scale, family.clone()),
            WHITE,
            width * scale,
        );
        job.halign = align;
        let fmt = &mut job.sections[0].format;
        fmt.line_height = Some(size * scale * style.height * if synced { 1. } else { 1.32 });
        fmt.extra_letter_spacing = -0.03 * size * scale;
        ui.painter().layout_job(job)
    };
    let galley = layout(scale);
    let h = galley.size().y / scale + if synced { size * 0.58 } else { 0. };
    let (rect, r) = ui.allocate_exact_size(
        vec2(width.max(1.), h.max(1.)),
        if synced {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if !ui.is_rect_visible(rect) {
        return r;
    }
    let shift = if motion && effect == 1 {
        8. * (1. - t)
    } else {
        0.
    };
    let x = match align {
        Align::Center => rect.center().x,
        Align::Max => rect.right(),
        _ => rect.left(),
    };
    let at = pos2(x + shift, rect.center().y - galley.size().y / 2.);
    let focus = r.hovered() || r.has_focus();
    let near = ui.ctx().animate_bool_with_time(
        r.id.with("near"),
        distance == 1,
        if motion { 0.35 } else { 0. },
    );
    let alpha = if !synced {
        0.88
    } else if focus {
        1.
    } else {
        (style.inactive / 100. + 0.18 * near) * if effect == 2 && motion { 0.75 } else { 1. }
    };
    let mut color = blend(
        WHITE.gamma_multiply(alpha),
        if style.highlight == 1 { accent } else { WHITE },
        t.clamp(0., 1.),
    );
    let clip = ui.clip_rect();
    if synced {
        let v = (rect.center().y - clip.top()) / clip.height();
        color = color.gamma_multiply((v / 0.12).min((1. - v) / 0.14).clamp(0., 1.));
    }
    let paint = |p: &Painter, delta: Vec2, c| {
        p.galley_with_override_text_color(at + delta, galley.clone(), c)
    };
    let blur = if synced && distance > 1 && !focus {
        style.line_blur
    } else {
        0.
    };
    if blur > 0. || (style.glow && on) {
        let radius = if blur > 0. { blur } else { 8. };
        for k in 0..16 {
            let angle = k as f32 * 2.4;
            paint(
                ui.painter(),
                Vec2::angled(angle) * radius * (k as f32 / 12.).sqrt(),
                color.gamma_multiply(if blur > 0. { 0.0625 } else { 0.015 }),
            );
        }
        if blur > 0. {
            return r;
        }
    }
    if karaoke && on && style.words {
        let words = text.split_whitespace().count().max(1);
        let mut index = 0;
        for row in &galley.rows {
            for run in row
                .glyphs
                .split(|g| g.chr.is_whitespace())
                .filter(|g| !g.is_empty())
            {
                let phase = (progress * words as f32 - index as f32).clamp(0., 1.);
                let dy = if !motion {
                    0.
                } else if style.word_effect == 0 {
                    (1. - phase).powi(3) * size * 0.13
                } else {
                    -(phase * std::f32::consts::PI).sin() * size * 0.12
                };
                let last = run.last().unwrap();
                let region = Rect::from_min_max(
                    pos2(run[0].pos.x - 1., row.rect.top()),
                    pos2(last.pos.x + last.advance_width + 1., row.rect.bottom()),
                )
                .translate(at.to_vec2() + vec2(0., dy));
                paint(
                    &ui.painter().with_clip_rect(region),
                    vec2(0., dy),
                    color.gamma_multiply(0.44 + 0.56 * phase),
                );
                index += 1;
            }
        }
    } else {
        paint(ui.painter(), Vec2::ZERO, color);
        let base = if style.weight >= 600. { 700. } else { 400. };
        if style.weight > base {
            paint(
                ui.painter(),
                vec2((style.weight - base) * size / 6000., 0.),
                color,
            );
        }
    }
    if synced {
        r.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        r
    }
}

impl App {
    pub(super) fn lyrics_screen(&mut self, ctx: &Context) {
        let t = self.current().cloned().unwrap_or_default();
        let a = self.accent();
        let synced = self.content.lyrics.iter().any(|l| l.time_ms > 0);
        let s = self.prefs.text.clone();
        if s.translate
            && !self.content.lyrics.is_empty()
            && self.content.translation_requested != Some(s.target)
        {
            self.content.translation_requested = Some(s.target);
            self.content.translated.clear();
            let rev = self.rev;
            let target = s.target;
            let text = self.content.lyrics.iter().map(|l| l.text.clone()).collect();
            self.task(
                crate::lyrics::translate::lines(target, text),
                move |app, r| {
                    if app.rev == rev && app.content.translation_requested == Some(target) {
                        match r {
                            Ok(v) => {
                                app.content.translated = v;
                                app.view.last_lyric = None;
                            }
                            Err(e) => eprintln!("[lyrics/translate] {e}"),
                        }
                    }
                },
            );
        }
        let motion = s.motion && self.prefs.motion;
        CentralPanel::default().frame(panel()).show(ctx, |ui| {
            let rect = ui.max_rect();
            ui.set_opacity(self.transition(0.2));
            self.lyrics_backdrop(ui, &t);
            if s.viz && self.prefs.motion {
                let playing = self.playing();
                let dt = ctx.input(|i| i.stable_dt.clamp(0.001, 0.08));
                for (level, band) in self.view.spectrum.iter_mut().zip(&self.meter.spectrum) {
                    let target = if playing {
                        f32::from_bits(band.load(std::sync::atomic::Ordering::Relaxed))
                            .clamp(0., 1.)
                    } else {
                        0.
                    };
                    let speed = if target > *level { 14. } else { 4.8 };
                    *level += (target - *level) * (1. - (-dt * speed).exp());
                }
                if playing || self.view.spectrum.iter().any(|v| *v > 0.002) {
                    ctx.request_repaint_after(Duration::from_millis(16));
                    let count = self.view.spectrum.len();
                    let step = rect.width() / count as f32;
                    for (i, energy) in self.view.spectrum.iter().copied().enumerate() {
                        let h = rect.height() * 0.34 * energy;
                        if h < 0.5 {
                            continue;
                        }
                        let bar = Rect::from_min_size(
                            rect.left_bottom() + vec2(i as f32 * step, -h),
                            vec2((step - 3.).max(1.), h),
                        );
                        ui.painter().rect_filled(
                            bar,
                            4.,
                            blend(a, WHITE, 0.48).gamma_multiply(0.10),
                        );
                    }
                }
            }
            ui.allocate_ui_with_layout(
                vec2(rect.width(), 60.),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 2.;
                    ui.add_space(22.);
                    self.cover(ui, t.cover_url.as_deref(), 36., false);
                    ui.add_space(8.);
                    ui.allocate_ui_with_layout(
                        vec2(300., 34.),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.spacing_mut().item_spacing.y = 1.;
                            self.links(ui, &t, 13., 11.5);
                        },
                    );
                    drag(ui, ui.available_width() - 184.);
                    if self.uid != 0 && icon(ui, REPEAT, "Загрузить текст заново", DIM)
                    {
                        self.load(Page::Lyrics, "Текст песни");
                    }
                    if self.uid != 0
                        && icon(
                            ui,
                            GEAR,
                            "Вид текста",
                            if self.view.lyrics_options { WHITE } else { DIM },
                        )
                    {
                        self.view.lyrics_options ^= true;
                        if !self.view.lyrics_options {
                            self.save_prefs();
                        }
                    }
                    if icon(
                        ui,
                        if self.playing() {
                            PAUSE_FILL
                        } else {
                            PLAY_FILL
                        },
                        "Воспроизведение",
                        WHITE,
                    ) {
                        self.toggle();
                    }
                    if icon(ui, SKIP_FORWARD_FILL, "Далее", WHITE) {
                        self.next(false);
                    }
                    if icon(ui, X, "Закрыть", WHITE) {
                        self.close_settings();
                    }
                },
            );
            if self.page != Page::Lyrics {
                return;
            }
            let w = rect.width();
            let pad = if w <= 980. {
                42.
            } else {
                (w * 0.06).clamp(36., 104.)
            };
            let gap = (w * 0.06).clamp(40., 96.);
            let col = (w - 2. * pad - gap) * 0.39;
            let cover = t.cover_url_large.as_deref().or(t.cover_url.as_deref());
            let no_lyrics = !self.loading && self.content.lyrics.is_empty();
            let show = no_lyrics || (s.show_art && w > 980. && cover.is_some());
            let footer = (s.origin && !self.content.lyrics.is_empty())
                || (s.credits && !self.content.writers.is_empty());
            let bottom = rect.bottom() - if footer { 46. } else { 10. };
            let mut area = Rect::from_min_max(pos2(pad, 64.), pos2(w - pad, bottom));
            if show {
                let side = if no_lyrics {
                    (w * 0.48).min(460.).min(rect.height() * 0.52)
                } else {
                    col.min(400.).min(rect.height() * 0.46)
                };
                let y = area.center().y - (side + if no_lyrics { 118. } else { 54. }) / 2.;
                let playing = ctx.animate_bool_with_time(
                    Id::new("lyric-art"),
                    self.playing(),
                    if self.prefs.motion { 0.8 } else { 0. },
                );
                let factor = 0.97 + 0.03 * ease(playing, 0.2, 0.8, 0.2, 1.);
                let box_rect = Rect::from_min_size(
                    pos2(if no_lyrics { (w - side) / 2. } else { pad }, y),
                    vec2(side, side + if no_lyrics { 118. } else { 60. }),
                );
                ui.scope_builder(UiBuilder::new().max_rect(box_rect), |ui| {
                    let (r, res) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
                    ui.painter().rect_filled(r, 12., SURFACE);
                    if let Some(tex) = cover.and_then(|url| self.art(url)) {
                        Image::new((tex, r.size()))
                            .corner_radius(12.)
                            .paint_at(ui, Rect::from_center_size(r.center(), r.size() * factor));
                    }
                    let fade = ctx.animate_bool_with_time(
                        res.id.with("tools"),
                        res.contains_pointer(),
                        if self.prefs.motion { 0.18 } else { 0. },
                    );
                    let mut action = None;
                    if fade > 0.001 {
                        let bottom = r.center_bottom() - vec2(0., 42. - 8. * (1. - fade));
                        let c = WHITE.gamma_multiply(fade);
                        for (i, glyph) in [
                            SHUFFLE,
                            SKIP_BACK_FILL,
                            if self.playing() {
                                PAUSE_FILL
                            } else {
                                PLAY_FILL
                            },
                            SKIP_FORWARD_FILL,
                            REPEAT,
                        ]
                        .iter()
                        .enumerate()
                        {
                            let pt = bottom + vec2((i as f32 - 2.) * 50., 0.);
                            let radius = if i == 2 { 26. } else { 19. };
                            let hot = res.hover_pos().is_some_and(|p| p.distance(pt) < radius);
                            let bg = if i == 2 {
                                c
                            } else {
                                Color32::from_black_alpha(if hot { 190 } else { 124 })
                                    .gamma_multiply(fade)
                            };
                            ui.painter().circle_filled(
                                pt,
                                radius * if hot { 1.06 } else { 1. },
                                bg,
                            );
                            let active =
                                i == 0 && self.player.shuffle || i == 4 && self.player.repeat != 0;
                            ui.painter().text(
                                pt,
                                Align2::CENTER_CENTER,
                                if i == 4 && self.player.repeat == 2 {
                                    REPEAT_ONCE
                                } else {
                                    *glyph
                                },
                                font(if i == 2 { 24. } else { 18. }, false),
                                if i == 2 {
                                    Color32::BLACK.gamma_multiply(fade)
                                } else if active {
                                    a.gamma_multiply(fade)
                                } else {
                                    c
                                },
                            );
                            if hot {
                                action = Some(i);
                            }
                        }
                        let like = r.right_top() + vec2(-34., 34.);
                        ui.painter().circle_filled(
                            like,
                            19.,
                            Color32::from_black_alpha(144).gamma_multiply(fade),
                        );
                        let liked = self.liked.contains(&t.id);
                        ui.painter().text(
                            like,
                            Align2::CENTER_CENTER,
                            if liked { HEART_FILL } else { HEART },
                            font(18., false),
                            if liked { a } else { c },
                        );
                        if res.hover_pos().is_some_and(|p| p.distance(like) < 20.) {
                            action = Some(5);
                        }
                    }
                    if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        match action {
                            Some(0) => self.player.shuffle ^= true,
                            Some(1) => self.play(self.player.index.saturating_sub(1)),
                            Some(2) => self.toggle(),
                            Some(3) => self.next(false),
                            Some(4) => self.player.repeat = (self.player.repeat + 1) % 3,
                            Some(5) => self.rate(t.id.clone(), false),
                            _ => self.fullscreen(),
                        }
                    }
                    ui.add_space(14.);
                    ui.spacing_mut().item_spacing.y = 1.;
                    if no_lyrics {
                        ui.vertical_centered(|ui| {
                            self.links(ui, &t, 20., 13.);
                        });
                        ui.add_space(10.);
                        let pos = self.pos();
                        let duration = t.duration_ms.unwrap_or(0);
                        ui.allocate_ui_with_layout(
                            vec2(side, 22.),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                label(ui, clock(pos), 11., false, DIM);
                                if let Some(f) = seek_bar(
                                    ui,
                                    (side - 84.).max(10.),
                                    pos as f32 / duration.max(1) as f32,
                                    a,
                                ) {
                                    self.seek_to((f * duration as f32) as i64);
                                }
                                label(ui, clock(duration), 11., false, DIM);
                            },
                        );
                    } else {
                        self.links(ui, &t, 15., 11.5);
                    }
                });
                area.min.x += col + gap;
            } else {
                let width = if w <= 980. {
                    area.width().min(760.)
                } else {
                    (area.width() * 0.92).min(860.)
                };
                area = Rect::from_center_size(area.center(), vec2(width, area.height()));
            }
            let delay = self.prefs.delays.get(&t.id).copied().unwrap_or(0);
            let pos = self.pos() - delay;
            let lines = &self.content.lyrics;
            let idx = active_line(lines, pos);
            if idx.is_none() {
                self.view.last_lyric = None;
            }
            if synced && s.highlight == 2 && s.words && self.playing() {
                ctx.request_repaint_after(Duration::from_millis(16));
            }
            let size = if synced {
                self.prefs.lyrics_size
            } else {
                (self.prefs.lyrics_size * 0.56).clamp(16., 26.)
            };
            let mut seek = None;
            if !no_lyrics {
                ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
                    ui.set_clip_rect(area);
                    ui.spacing_mut().item_spacing.y = 0.;
                    ScrollArea::vertical()
                        .id_salt(("lyrics", self.rev))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width((area.width() - 12.).max(1.));
                            if self.loading {
                                ui.spinner();
                            } else if !self.error.is_empty() {
                                ui.colored_label(Color32::LIGHT_RED, &self.error);
                            } else if lines.is_empty() {
                                label(ui, "Текст пока недоступен", 18., true, DIM);
                            }
                            ui.add_space(if synced { area.height() / 2. } else { 24. });
                            for (i, l) in lines.iter().enumerate() {
                                let distance = idx.map_or(usize::MAX, |v| v.abs_diff(i));
                                let end = lines
                                    .get(i + 1)
                                    .map(|n| n.time_ms)
                                    .or(t.duration_ms)
                                    .unwrap_or(l.time_ms + 4000);
                                let progress = ((pos - l.time_ms) as f32
                                    / (end - l.time_ms).max(1) as f32)
                                    .clamp(0., 1.);
                                let tr = self
                                    .content
                                    .translated
                                    .get(i)
                                    .filter(|v| s.translate && !v.is_empty());
                                let text = if s.mode == 1 {
                                    tr.unwrap_or(&l.text)
                                } else {
                                    &l.text
                                };
                                let mut r = draw_line(
                                    ui, &s, text, size, distance, progress, a, synced, motion,
                                );
                                if let Some(tr) = tr.filter(|_| s.mode == 0) {
                                    let sub =
                                        ui.add(
                                            Label::new(
                                                RichText::new(tr)
                                                    .font(font(size * 0.62, false))
                                                    .italics()
                                                    .color(WHITE.gamma_multiply(
                                                        if distance == 0 { 0.66 } else { 0.34 },
                                                    )),
                                            )
                                            .wrap()
                                            .sense(Sense::click()),
                                        );
                                    r = r.union(sub);
                                    ui.add_space(size * 0.22);
                                }
                                if synced
                                    && self.prefs.lyrics_follow
                                    && distance == 0
                                    && self.view.last_lyric != Some(i)
                                {
                                    let anim = if motion && self.view.last_lyric.is_some() {
                                        ui.style().scroll_animation
                                    } else {
                                        egui::style::ScrollAnimation::none()
                                    };
                                    r.scroll_to_me_animation(Some(Align::Center), anim);
                                    self.view.last_lyric = Some(i);
                                }
                                if synced && r.clicked() {
                                    seek = Some((l.time_ms + delay).max(0));
                                }
                            }
                            ui.add_space(if synced { area.height() / 2. } else { 72. });
                        });
                });
            }
            if footer {
                let mut parts = Vec::new();
                if s.credits && !self.content.writers.is_empty() {
                    parts.push(format!("Авторы   {}", self.content.writers.join(", ")));
                }
                if s.origin && !lines.is_empty() {
                    parts.push(format!("Источник   {}", self.content.origin));
                }
                ui.scope_builder(
                    UiBuilder::new().max_rect(Rect::from_min_max(
                        pos2(pad, bottom + 8.),
                        pos2(w - pad, rect.bottom()),
                    )),
                    |ui| {
                        label(
                            ui,
                            parts.join("     "),
                            11.5,
                            false,
                            WHITE.gamma_multiply(0.55),
                        )
                    },
                );
            }
            if let Some(ms) = seek {
                self.seek_to(ms);
            }
            if self.view.lyrics_options {
                let popup = Area::new(Id::new("lyric-options"))
                    .order(Order::Foreground)
                    .fixed_pos(pos2(w - 322., 58.))
                    .movable(false)
                    .show(ctx, |ui| {
                        egui::Frame::new()
                            .fill(Color32::from_rgb(25, 25, 28))
                            .corner_radius(12.)
                            .stroke(Stroke::new(1.0_f32, WHITE.gamma_multiply(0.1)))
                            .inner_margin(13)
                            .show(ui, |ui| {
                                ui.set_width(278.);
                                ScrollArea::vertical()
                                    .scroll_bar_visibility(
                                        egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
                                    )
                                    .max_height((rect.height() * 0.74).min(620.) - 26.)
                                    .show(ui, |ui| {
                                        options(
                                            ui,
                                            &mut self.prefs,
                                            a,
                                            synced.then_some(t.id.as_str()),
                                        );
                                    });
                            });
                    });
                if s.provider != self.prefs.text.provider {
                    self.load(Page::Lyrics, "Текст песни");
                }
                if popup.response.clicked_elsewhere()
                    && !ctx.memory(|m| m.any_popup_open())
                    && s.provider == self.prefs.text.provider
                    && ctx.input(|i| i.pointer.interact_pos().is_some_and(|p| p.y > 60.))
                {
                    self.view.lyrics_options = false;
                    self.save_prefs();
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sync_preserves_intro_and_delay() {
        let lines = [1000, 2000].map(|time_ms| LyricsLineDto {
            time_ms,
            text: String::new(),
        });
        assert_eq!(active_line(&lines, 999), None);
        assert_eq!(active_line(&lines, 2000 - 100), Some(0));
        assert_eq!(active_line(&lines, 2000), Some(1));
    }
    #[test]
    fn spring_overshoots_and_settles() {
        let spring = |t| ease(t, 0.22, 1.45, 0.36, 1.);
        assert_eq!(spring(0.), 0.);
        assert!(spring(0.5) > 1.);
        assert_eq!(spring(1.), 1.);
    }
    #[test]
    fn older_preferences_keep_size() {
        let p: Prefs = serde_json::from_str(r#"{"lyrics_size":29.0}"#).unwrap();
        assert_eq!(p.lyrics_size, 29.);
        assert_eq!(p.text.height, 1.18);
        assert!(p.delays.is_empty());
    }
}

mod settings;
mod render;
use render::{draw_line, ease};
use super::*;
pub(super) use settings::options;

const DEFAULT_LYRIC_WEIGHT: f32 = 800.;
const REGULAR_LYRIC_WEIGHT: f32 = 450.;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct LyricsStyle {
    #[serde(default)]
    typography_version: u8,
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
            typography_version: 2,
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
            weight: DEFAULT_LYRIC_WEIGHT,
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

impl LyricsStyle {
    pub(crate) fn migrate_typography(&mut self) {
        if self.typography_version < 2 {
            let previous_default = if self.typography_version == 0 { 700. } else { REGULAR_LYRIC_WEIGHT };
            if self.face == 0 && self.weight == previous_default {
                self.weight = DEFAULT_LYRIC_WEIGHT;
            }
            self.typography_version = 2;
        }
    }

    fn line_font(&self, size: f32, weight: f32) -> FontId {
        let family = match self.face {
            1 => "serif",
            2 => "jetbrains",
            3 => "custom",
            _ if weight >= 600. => "golos-bold",
            _ => "golos",
        };
        FontId::new(size, FontFamily::Name(family.into()))
    }
}

#[test]
fn upgrades_only_the_old_default_lyric_weight() {
    let mut lyrics: LyricsStyle = serde_json::from_str(r#"{"face":0,"weight":700}"#).unwrap();
    lyrics.migrate_typography();
    assert_eq!(lyrics.weight, DEFAULT_LYRIC_WEIGHT);
    assert_eq!(
        lyrics.line_font(36., lyrics.weight).family,
        FontFamily::Name("golos-bold".into())
    );

    let mut regular: LyricsStyle =
        serde_json::from_str(r#"{"typography_version":1,"face":0,"weight":450}"#).unwrap();
    regular.migrate_typography();
    assert_eq!(regular.weight, DEFAULT_LYRIC_WEIGHT);

    lyrics.weight = 700.;
    let saved = serde_json::to_string(&lyrics).unwrap();
    let mut lyrics: LyricsStyle = serde_json::from_str(&saved).unwrap();
    lyrics.migrate_typography();
    assert_eq!(lyrics.weight, 700.);

    let mut custom: LyricsStyle = serde_json::from_str(r#"{"face":3,"weight":700}"#).unwrap();
    custom.migrate_typography();
    assert_eq!(custom.weight, 700.);
}

fn active_line(lines: &[LyricsLineDto], pos: i64) -> Option<usize> {
    lines.partition_point(|l| l.time_ms <= pos).checked_sub(1)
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
            let mut menu_response =
                ui.interact(rect, ui.id().with("lyrics-track-menu"), Sense::click());
            ui.set_opacity(self.transition(0.2));
            self.lyrics_backdrop(ui, &t);
            if s.viz && self.prefs.motion {
                let playing = self.playing();
                let gain = if self.player.muted {
                    0.
                } else {
                    self.prefs.volume.clamp(0., 1.)
                };
                let dt = ctx.input(|i| i.stable_dt.clamp(0.001, 0.08));
                for (level, band) in self.view.spectrum.iter_mut().zip(&self.meter.spectrum) {
                    let target = if playing {
                        f32::from_bits(band.load(std::sync::atomic::Ordering::Relaxed))
                            .clamp(0., 1.)
                            * gain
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
                            blend(a, ink(), 0.48).gamma_multiply(0.10),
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
                    let cover = self.cover(ui, t.cover_url.as_deref(), 36., false);
                    if !t.id.is_empty() {
                        self.track_menu(cover, &t, None);
                    }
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
                    if self.uid != 0 && icon(ui, REPEAT, "Загрузить текст заново", ink_dim())
                    {
                        self.load(Page::Lyrics, "Текст песни");
                    }
                    if self.uid != 0
                        && icon(
                            ui,
                            GEAR,
                            "Вид текста",
                            if self.view.lyrics_options { ink() } else { ink_dim() },
                        )
                    {
                        self.view.lyrics_options ^= true;
                        if !self.view.lyrics_options {
                            self.save_prefs();
                        }
                    }
                    self.transport_play(ui, ink(), 30.);
                    if icon(ui, SKIP_FORWARD_FILL, "Далее", ink()) {
                        self.next(false);
                    }
                    if icon(ui, X, "Закрыть", ink()) {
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
                    ui.painter().rect_filled(r, 12., surface());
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
                        let c = ink().gamma_multiply(fade);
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
                            if i == 2 && self.track_loading() {
                                self.paint_loading_arc(
                                    ui,
                                    pt,
                                    11.,
                                    Color32::BLACK.gamma_multiply(fade),
                                );
                            } else {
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
                            }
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
                    let res = res.on_hover_cursor(CursorIcon::PointingHand);
                    if res.clicked() {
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
                    if !t.id.is_empty() {
                        self.track_menu(res, &t, None);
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
                                label(ui, clock(pos), 11., false, ink_dim());
                                self.transport_seek(ui, (side - 84.).max(10.), pos, duration);
                                label(ui, clock(duration), 11., false, ink_dim());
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
            let delay = self.prefs.lyric_delay(&t.id);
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
                                error_text(ui, &self.error);
                            } else if lines.is_empty() {
                                label(ui, "Текст пока недоступен", 18., true, ink_dim());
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
                                if r.secondary_clicked() || r.context_menu_opened() {
                                    menu_response = r.clone();
                                }
                                if let Some(tr) = tr.filter(|_| s.mode == 0) {
                                    let sub =
                                        ui.add(
                                            Label::new(
                                                RichText::new(tr)
                                                    .font(s.line_font(
                                                        size * 0.62,
                                                        REGULAR_LYRIC_WEIGHT,
                                                    ))
                                                    .italics()
                                                    .color(ink().gamma_multiply(
                                                        if distance == 0 { 0.66 } else { 0.34 },
                                                    )),
                                            )
                                            .wrap()
                                            .sense(Sense::click()),
                                        );
                                    if sub.secondary_clicked() || sub.context_menu_opened() {
                                        menu_response = sub.clone();
                                    }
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
                            ink().gamma_multiply(0.55),
                        )
                    },
                );
            }
            if let Some(ms) = seek {
                self.seek_to(ms);
            }
            if !t.id.is_empty() {
                self.track_menu(menu_response, &t, None);
            }
            if self.view.lyrics_options {
                let popup = Area::new(Id::new("lyric-options"))
                    .order(Order::Foreground)
                    .fixed_pos(pos2(w - 322., 58.))
                    .movable(false)
                    .show(ctx, |ui| {
                        egui::Frame::new()
                            .fill(surface())
                            .corner_radius(12.)
                            .stroke(Stroke::new(1.0_f32, ink().gamma_multiply(0.1)))
                            .inner_margin(13)
                            .show(ui, |ui| {
                                ui.set_width(278.);
                                ScrollArea::vertical()
                                    .scroll_bar_visibility(
                                        egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
                                    )
                                    .max_height((rect.height() * 0.74).min(620.) - 26.)
                                    .show(ui, |ui| {
                                        if self.error.starts_with("Не удалось сохранить тайминг")
                                        {
                                            error_text(ui, &self.error);
                                        }
                                        options(
                                            ui,
                                            &mut self.prefs,
                                            a,
                                            synced.then_some(t.id.as_str()),
                                        );
                                    });
                            });
                    });
                if self.prefs.lyric_delay(&t.id) != delay {
                    match self.try_save_prefs() {
                        Err(error) => {
                            self.error = format!("Не удалось сохранить тайминг · {error}")
                        }
                        Ok(()) if self.error.starts_with("Не удалось сохранить тайминг") => {
                            self.error.clear()
                        }
                        Ok(()) => {}
                    }
                }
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

use super::*;
use studio::layout::{Item, Player, Volume, VolumeDisplay};
impl App {
    pub(in crate::ui) fn player_bar(&mut self, ctx: &Context) {
        let design = self.studio.design(&self.prefs);
        let color = design.and_then(|d| d.player);
        let mut p = design.map(|d| d.layout.player.clone()).unwrap_or_default();
        p.volume.set_mode(self.prefs.volume_display(&p.volume));
        let track = self.current().cloned();
        let local = track.as_ref().is_none_or(|t| t.id.starts_with("local:"));
        let mut rows: Vec<_> = p
            .items
            .iter()
            .filter(|a| {
                !a.hidden
                    && match a.key.as_str() {
                        "like" | "dislike" | "lyrics" => !local,
                        "queue" | "quality" => self.uid != 0,
                        _ => true,
                    }
            })
            .collect();
        let title_size = rows
            .iter()
            .find(|a| a.key == "title")
            .map_or(0., |a| p.panel.face(a).size);
        let badge = self.prefs.censor_badge && self.player.stream_label == "FckCensorData";
        let mut height = (title_size * 2.7 + if badge { 12. } else { 0. }).max(40.);
        if rows.iter().any(|a| a.key == "cover") {
            height = height.max(p.cover as f32);
        }
        let area_height = (height + 36.).max(self.prefs.player_height) + 2. * p.panel.inset as f32;
        TopBottomPanel::bottom("player")
            .exact_height(area_height)
            .frame(panel())
            .show_separator_line(false)
            .show(ctx, |ui| {
                let bounds = self.studio.backdrop(ui, &self.prefs, &p.panel, color);
                self.player_spectrum(ui, bounds.shrink2(vec2(p.panel.radius as f32, 2.)));
                let r = bounds.shrink2(vec2(20., 6.));
                let y = if p.top {
                    r.top() + 10.
                } else {
                    r.bottom() - 10.
                };
                let position = self.pos();
                let duration = track
                    .as_ref()
                    .and_then(|t| t.duration_ms)
                    .unwrap_or_default();
                let rail =
                    Rect::from_center_size(pos2(r.center().x, y), vec2(r.width() - 96., 16.));
                let mut b = ui.new_child(
                    UiBuilder::new()
                        .id_salt("timeline")
                        .max_rect(rail)
                        .layout(Layout::left_to_right(Align::Center)),
                );
                let rail = p.timeline.hover(&mut b, rail, self.prefs.motion);
                let mut timeline = b.new_child(
                    UiBuilder::new()
                        .max_rect(rail)
                        .layout(Layout::left_to_right(Align::Center)),
                );
                self.transport_seek(&mut timeline, rail.width(), position, duration);
                for (x, time) in [(r.left() + 16., position), (r.right() - 16., duration)] {
                    ui.painter().text(
                        pos2(x, y),
                        Align2::CENTER_CENTER,
                        clock(time),
                        font(11., false),
                        p.panel.ink(),
                    );
                }
                let id = Id::new("player-track");
                let current = track.as_ref().map(|t| t.id.clone()).unwrap_or_default();
                let changed = ctx.data_mut(|d| {
                    let old = d.get_temp::<String>(id);
                    d.insert_temp(id, current.clone());
                    old.is_some_and(|v| v != current)
                });
                let pulse = p
                    .track
                    .pulse(ctx, id.with("change"), changed, self.prefs.motion);
                let width = |key: &str| match key {
                    "cover" => p.cover_width as f32,
                    "title" => 98.,
                    "volume" => p.volume.control_width(),
                    "play" => 40.,
                    _ => 30.,
                };
                let total = |rows: &[&Item]| rows.iter().map(|a| width(&a.key) + 6.).sum::<f32>();
                for key in [
                    "quality", "mini", "lyrics", "dislike", "repeat", "shuffle", "cover", "queue",
                    "like", "title",
                ] {
                    if total(&rows) <= r.width() {
                        break;
                    }
                    rows.retain(|a| a.key != key);
                }
                let extra = (r.width() - total(&rows)).max(0.);
                let pivot = rows
                    .iter()
                    .position(|a| a.key == "play")
                    .unwrap_or(rows.len() / 2);
                // Leave previous/play/next together when distributing surplus space.
                let left_gap = pivot.saturating_sub(2);
                let right_gap = (pivot + 3).min(rows.len());
                let left = (r.width() / 2. - total(&rows[..pivot]) - 20.).clamp(0., extra);
                let title = rows.iter().position(|a| a.key == "title");
                let growth = if title.is_some_and(|i| i < pivot) {
                    left.min(200.)
                } else if title.is_some_and(|i| i > pivot) {
                    (extra - left).min(200.)
                } else {
                    0.
                };
                let mut x = r.left();
                let y = r.center().y + if p.top { 12. } else { -12. };
                for (i, a) in rows.iter().enumerate() {
                    if i == left_gap {
                        x += left
                            - if title.is_some_and(|i| i < pivot) {
                                growth
                            } else {
                                0.
                            };
                    }
                    if i == right_gap {
                        x += extra
                            - left
                            - if title.is_some_and(|i| i > pivot) {
                                growth
                            } else {
                                0.
                            };
                    }
                    let w = width(&a.key) + if a.key == "title" { growth } else { 0. };
                    let rect = Rect::from_center_size(pos2(x + w / 2., y), vec2(w, height));
                    let mut b = ui.new_child(UiBuilder::new().id_salt(&a.key).max_rect(rect));
                    let mut rect = a.motion.hover(&mut b, rect, self.prefs.motion);
                    if matches!(a.key.as_str(), "cover" | "title") {
                        rect = p.track.apply(&mut b, rect, pulse);
                    }
                    let mut row = b.new_child(
                        UiBuilder::new()
                            .max_rect(rect)
                            .layout(Layout::left_to_right(Align::Center)),
                    );
                    self.strip_item(&mut row, a, &p, track.as_ref());
                    x += w + 6.;
                }
            });
    }
    fn strip_item(&mut self, ui: &mut Ui, a: &Item, p: &Player, track: Option<&TrackDto>) {
        let ctx = ui.ctx().clone();
        let accent = self.accent();
        let c = p.panel.ink();
        let key = a.key.as_str();
        match key {
            "cover" => {
                let (r, res) = ui.allocate_exact_size(
                    vec2(p.cover_width as f32, p.cover as f32),
                    Sense::click(),
                );
                if let Some(texture) = track
                    .and_then(|t| t.cover_url.as_deref())
                    .and_then(|url| self.art(url))
                {
                    let uv = Rect::from_center_size(
                        pos2(0.5, 0.5),
                        vec2(r.aspect_ratio().min(1.), (1. / r.aspect_ratio()).min(1.)),
                    );
                    Image::new((texture, r.size()))
                        .uv(uv)
                        .corner_radius(studio::corners().covers)
                        .paint_at(ui, r);
                } else {
                    ui.painter()
                        .rect_filled(r, studio::corners().covers, raised());
                    ui.painter().text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        MUSIC_NOTES_SIMPLE,
                        font(18., false),
                        c,
                    );
                }
                if let Some(t) = track {
                    if res.clicked() {
                        self.fullscreen();
                    }
                    self.track_menu(res, t, None);
                }
            }
            "title" => {
                let face = p.panel.face(a);
                if let Some(t) = track {
                    let mut b = ui.new_child(
                        UiBuilder::new()
                            .max_rect(ui.max_rect())
                            .layout(Layout::top_down(Align::Min)),
                    );
                    b.spacing_mut().item_spacing.y = 1.;
                    b.spacing_mut().interact_size.y = 0.;
                    b.set_clip_rect(ui.max_rect().intersect(ui.clip_rect()));
                    let badge =
                        self.prefs.censor_badge && self.player.stream_label == "FckCensorData";
                    b.add_space(
                        ((b.available_height() - face.size * 2.6 - if badge { 12. } else { 0. })
                            / 2.)
                            .max(0.),
                    );
                    self.styled_links(
                        &mut b,
                        t,
                        face.size,
                        (face.size - 1.).max(10.),
                        Some((face.family, p.panel.text.map(rgb))),
                    );
                    if badge {
                        label(&mut b, "без цензуры", 9., true, accent);
                    }
                } else {
                    ui.add(
                        Label::new(RichText::new("Ничего не играет").font(face).color(c))
                            .truncate(),
                    );
                }
            }
            "like" | "dislike" => {
                if let Some(t) = track {
                    let like = key == "like";
                    let on = if like {
                        self.liked.contains(&t.id)
                    } else {
                        self.is_disliked(&t.id)
                    };
                    let (r, res) = ui.allocate_exact_size(Vec2::splat(30.), Sense::click());
                    let motion = if like { &p.like } else { &p.dislike };
                    let pulse =
                        motion.pulse(&ctx, res.id.with(key), res.clicked(), self.prefs.motion);
                    let r = motion.apply(ui, r, pulse);
                    ui.painter().text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        if !like {
                            THUMBS_DOWN
                        } else if on {
                            HEART_FILL
                        } else {
                            HEART
                        },
                        font(17. + pulse * 4., false),
                        if on { accent } else { c },
                    );
                    if res
                        .on_hover_text(if like {
                            "Мне нравится"
                        } else {
                            "Не нравится"
                        })
                        .clicked()
                    {
                        if like {
                            self.rate(t.id.clone(), false);
                        } else {
                            self.dislike_current();
                        }
                    }
                }
            }
            "play" => self.transport_play(ui, accent, 38.),
            "prev" => {
                if icon(ui, SKIP_BACK_FILL, "Предыдущий трек", c) {
                    self.play(self.player.index.saturating_sub(1));
                }
            }
            "next" => {
                if icon(ui, SKIP_FORWARD_FILL, "Следующий трек", c) {
                    self.next(false);
                }
            }
            "shuffle" => {
                if icon(
                    ui,
                    SHUFFLE,
                    "Перемешать",
                    if self.player.shuffle { accent } else { c },
                ) {
                    self.player.shuffle ^= true;
                }
            }
            "repeat" => {
                if icon(
                    ui,
                    if self.player.repeat == 2 {
                        REPEAT_ONCE
                    } else {
                        REPEAT
                    },
                    "Повтор",
                    if self.player.repeat > 0 { accent } else { c },
                ) {
                    self.player.repeat = (self.player.repeat + 1) % 3;
                }
            }
            "mute" => {
                if icon(
                    ui,
                    if self.player.muted {
                        SPEAKER_SLASH
                    } else {
                        SPEAKER_HIGH
                    },
                    "Звук",
                    c,
                ) {
                    self.player.muted ^= true;
                    self.volume();
                }
            }
            "queue" => {
                if icon(
                    ui,
                    QUEUE,
                    "Очередь",
                    if self.view.drawer { accent } else { c },
                ) {
                    self.view.drawer ^= true;
                }
            }
            "lyrics" => {
                if icon(ui, MICROPHONE_STAGE, "Текст песни", c) {
                    self.open(Page::Lyrics, "Текст песни");
                }
            }
            "mini" => {
                if mini_button(ui) {
                    self.switch_mini(&ctx);
                }
            }
            "quality" => self.quality_menu(ui),
            "volume" => self.volume_rail(ui, &p.volume),
            _ => (),
        }
    }
    fn volume_rail(&mut self, ui: &mut Ui, v: &Volume) {
        let volume = self.prefs.volume.clamp(0., 1.);
        let level = Volume::level(self.player.muted, volume);
        let mode = v.mode();
        let mut new = None;
        let mut hovered = false;
        if mode != VolumeDisplay::Percent {
            let mut bands = [0.; 32];
            if v.shape == studio::Shape::Spectrum && self.prefs.motion && self.playing() {
                for (value, band) in bands.iter_mut().zip(&self.meter.spectrum) {
                    *value = f32::from_bits(band.load(std::sync::atomic::Ordering::Relaxed))
                        .clamp(0., 1.) * level;
                }
                ui.ctx().request_repaint_after(Duration::from_millis(32));
            }
            let rail = v.rail(&bands, self.studio.asset(ui.ctx(), &self.prefs, "volume"));
            ui.add_space(10.);
            let (slider_value, response) =
                bar_impl(ui, v.width as f32, level, self.accent(), false, Some(rail));
            hovered = response.hovered();
            new = slider_value;
            if mode == VolumeDisplay::Slider {
                let popup_id = response.id.with("volume_input");
                let response = response.on_hover_text(format!(
                    "Громкость: {}%\nПКМ или двойной клик — точный ввод",
                    (volume * 100.).round() as i32
                ));
                if response.secondary_clicked() || response.double_clicked() {
                    new = None;
                    ui.memory_mut(|m| m.toggle_popup(popup_id));
                }
                egui::popup::popup_above_or_below_widget(
                    ui,
                    popup_id,
                    &response,
                    egui::AboveOrBelow::Above,
                    egui::PopupCloseBehavior::CloseOnClickOutside,
                    |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Громкость");
                            if let Some(value) = Self::volume_percent(ui, volume) {
                                new = Some(value);
                            }
                        });
                    },
                );
            }
        }
        if mode != VolumeDisplay::Slider {
            let inner = ui.scope(|ui| Self::volume_percent(ui, new.unwrap_or(volume)));
            hovered |= inner.response.contains_pointer();
            new = inner.inner.or(new);
        }
        if hovered {
            let (scroll, shift) = ui.input(|i| (i.raw_scroll_delta.y, i.modifiers.shift));
            if scroll != 0. {
                let step = if shift { 0.01 } else { 0.05 };
                new = Some((volume + (scroll / 50.) * step).clamp(0., 1.));
            }
        }
        if let Some(value) = new {
            self.prefs.volume = value;
            self.player.muted = false;
            self.volume();
        }
    }

    fn volume_percent(ui: &mut Ui, volume: f32) -> Option<f32> {
        let mut percent = (volume * 100.).round() as i32;
        ui.add_sized(
            [52., 26.],
            DragValue::new(&mut percent)
                .range(0..=100)
                .suffix("%")
                .update_while_editing(false),
        )
        .changed()
        .then_some(percent as f32 / 100.)
    }
}

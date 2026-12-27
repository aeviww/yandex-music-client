use super::*;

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
    let rail = Rect::from_min_size(r.left_center() - vec2(0., 2.), vec2(w, 4.));
    ui.painter().rect_filled(rail, 2., Color32::from_gray(50));
    if f > 0. {
        ui.painter()
            .rect_filled(Rect::from_min_size(rail.min, vec2(w * f, 4.)), 2., c);
    }
    ui.painter()
        .circle_filled(p, if seek || response.hovered() { 7. } else { 6. }, c);
    if !seek || response.clicked() || response.drag_stopped() {
        pointer
    } else {
        None
    }
}
impl App {
    pub(super) fn player_bar(&mut self, ctx: &Context) {
        let accent = self.accent();
        let track = self.current().cloned();
        let duration = track
            .as_ref()
            .and_then(|track| track.duration_ms)
            .unwrap_or_default();
        let position = self.pos();
        TopBottomPanel::bottom("player")
            .exact_height(self.prefs.player_height)
            .show_separator_line(false)
            .frame(panel())
            .show(ctx, |ui| {
                let r = ui.max_rect();
                ui.painter().hline(
                    r.x_range(),
                    r.top() + 0.5,
                    Stroke::new(1.0_f32, Color32::from_gray(46)),
                );
                self.player_spectrum(ui, r);
                let side = (r.width() * 0.246).max(130.);
                let center = r.center();
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(Rect::from_center_size(
                            pos2(r.left() + side / 2., center.y),
                            vec2(side - 28., 48.),
                        ))
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| self.player_track(ui, track.as_ref(), accent),
                );
                let control_y = r.top() + r.height() * 0.38;
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(Rect::from_center_size(
                            pos2(center.x, control_y),
                            vec2(190., 32.),
                        ))
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| self.player_transport(ui, accent),
                );
                let seek_y = r.bottom() - r.height() * 0.22;
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(Rect::from_center_size(
                            pos2(center.x, seek_y),
                            vec2((r.width() - 2. * side).max(160.), 16.),
                        ))
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| {
                        ui.add_sized(
                            vec2(28., 16.),
                            Label::new(
                                RichText::new(clock(position))
                                    .font(font(11., false))
                                    .color(ink_muted()),
                            )
                            .truncate(),
                        );
                        let width = (ui.available_width() - 32.).max(1.);
                        self.transport_seek(ui, width, position, duration);
                        label(ui, clock(duration), 11., false, ink_muted());
                    },
                );
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(Rect::from_min_size(
                            pos2(r.right() - side, center.y - 24.),
                            vec2(side - 16., 48.),
                        ))
                        .layout(Layout::right_to_left(Align::Center)),
                    |ui| self.player_tools(ui, ctx, track.as_ref(), accent),
                );
            });
    }

    fn player_track(&mut self, ui: &mut Ui, track: Option<&TrackDto>, accent: Color32) {
        let Some(track) = track else {
            self.cover(ui, None, 48., false);
            label(ui, "Ничего не играет", 13., false, ink_dim());
            return;
        };
        let cover = self.cover(ui, track.cover_url.as_deref(), 48., false);
        if cover.clicked() {
            self.fullscreen();
        }
        if self.track_menu(cover, track, None) {
            return;
        }
        ui.add_space(5.);
        let reactions = !track.id.starts_with("local:") && ui.available_width() >= 124.;
        let reserve = if reactions { 67. } else { 0. };
        let badge = self.prefs.censor_badge && self.player.stream_label == "FckCensorData";
        let spacing = 2.;
        let height = ui.fonts(|fonts| {
            let metadata = fonts.row_height(&font(13., true))
                + fonts.row_height(&font(12., false))
                + spacing;
            if badge {
                metadata + fonts.row_height(&font(9., true)) + spacing
            } else {
                metadata
            }
        });
        ui.allocate_ui_with_layout(
            vec2((ui.available_width() - reserve).max(1.), height),
            Layout::top_down(Align::Min),
            |ui| {
                ui.spacing_mut().item_spacing.y = spacing;
                ui.spacing_mut().interact_size.y = 0.;
                self.links(ui, track, 13., 12.);
                if badge {
                    label(ui, "без цензуры", 9., true, accent);
                }
            },
        );
        if reactions {
            let liked = self.liked.contains(&track.id);
            if icon(
                ui,
                if liked { HEART_FILL } else { HEART },
                "Мне нравится",
                if liked { accent } else { ink_dim() },
            ) {
                self.rate(track.id.clone(), false);
            }
            let disliked = self.is_disliked(&track.id);
            if icon(
                ui,
                THUMBS_DOWN,
                if disliked { "Убрать из «Не нравится»" } else { "Не нравится" },
                if disliked { accent } else { ink_dim() },
            ) {
                self.dislike_current();
            }
        }
    }

    fn player_transport(&mut self, ui: &mut Ui, accent: Color32) {
        ui.spacing_mut().item_spacing.x = 9.;
        if icon(
            ui,
            SHUFFLE,
            "Перемешать",
            if self.player.shuffle {
                accent
            } else {
                ink_muted()
            },
        ) {
            self.player.shuffle ^= true;
        }
        if icon(ui, SKIP_BACK_FILL, "Предыдущий трек", ink_dim()) {
            self.play(self.player.index.saturating_sub(1));
        }
        self.transport_play(ui, accent, 32.);
        if icon(ui, SKIP_FORWARD_FILL, "Следующий трек", ink_dim()) {
            self.next(false);
        }
        if icon(
            ui,
            if self.player.repeat == 2 {
                REPEAT_ONCE
            } else {
                REPEAT
            },
            "Повтор",
            if self.player.repeat > 0 {
                accent
            } else {
                ink_muted()
            },
        ) {
            self.player.repeat = (self.player.repeat + 1) % 3;
        }
    }

    pub(super) fn transport_play(&mut self, ui: &mut Ui, accent: Color32, size: f32) {
        let loading = self.track_loading();
        let symbol = if loading {
            ""
        } else if self.playing() {
            PAUSE_FILL
        } else {
            PLAY_FILL
        };
        let title = if self.player.loading {
            "Загрузка трека"
        } else if loading {
            "Буферизация"
        } else if self.playing() {
            "Пауза"
        } else {
            "Воспроизвести"
        };
        let glyph = accent_text(accent);
        let play = btn(ui, symbol, size, size, accent, glyph, 16.).on_hover_text(title);
        play.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, title));
        if loading {
            self.paint_loading_arc(ui, play.rect.center(), size * 0.235, glyph);
        }
        if play.clicked() {
            self.toggle();
        }
    }

    pub(super) fn paint_loading_arc(&self, ui: &Ui, center: Pos2, radius: f32, glyph: Color32) {
        let time = if self.prefs.motion {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
            ui.input(|input| input.time) as f32
        } else {
            0.
        };
        ui.painter().circle_stroke(
            center,
            radius,
            Stroke::new(1.7_f32, glyph.gamma_multiply(0.23)),
        );
        let tau = std::f32::consts::TAU;
        let start = time * tau * 0.85;
        let sweep = tau * (0.25 + 0.22 * (1. + (time * tau * 0.62).sin()));
        let points = (0..=24)
            .map(|step| {
                let angle = start + step as f32 / 24. * sweep;
                let (y, x) = angle.sin_cos();
                center + vec2(x, y) * radius
            })
            .collect();
        ui.painter()
            .add(egui::Shape::line(points, Stroke::new(1.8_f32, glyph)));
    }

    pub(super) fn transport_seek(&mut self, ui: &mut Ui, width: f32, position: i64, duration: i64) {
        let accent = self.accent();
        if self.player.loading {
            let (rect, _) = ui.allocate_exact_size(vec2(width.max(1.), 16.), Sense::hover());
            let rail = Rect::from_center_size(rect.center(), vec2(rect.width(), 4.));
            ui.painter().rect_filled(rail, 2., divider());
            let phase = if self.prefs.motion {
                ui.input(|input| input.time).rem_euclid(1.15) as f32 / 1.15
            } else {
                0.5
            };
            let segment = rail.width() * 0.24;
            let left = rail.left() + phase * (rail.width() + segment) - segment;
            let progress =
                Rect::from_min_size(pos2(left, rail.top()), vec2(segment, rail.height()))
                    .intersect(rail);
            if progress.is_positive() {
                ui.painter().rect_filled(progress, 2., accent);
            }
        } else if let Some(value) =
            seek_bar(ui, width, position as f32 / duration.max(1) as f32, accent)
        {
            if duration > 0 {
                self.seek_to((value * duration as f32) as i64);
            }
        }
    }

    fn player_tools(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        track: Option<&TrackDto>,
        accent: Color32,
    ) {
        let width = ui.available_width();
        ui.spacing_mut().item_spacing.x = 4.;
        if let Some(value) = bar(
            ui,
            (width - 118.).clamp(34., 74.),
            if self.player.muted {
                0.
            } else {
                self.prefs.volume
            },
            accent,
        ) {
            self.player.muted = false;
            self.prefs.volume = value;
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
            ink_muted(),
        ) {
            self.player.muted ^= true;
            self.volume();
        }
        if self.uid != 0
            && icon(
                ui,
                QUEUE,
                "Очередь",
                if self.view.drawer {
                    accent
                } else {
                    ink_muted()
                },
            )
        {
            self.view.drawer ^= true;
        }
        if width >= 176. && mini_button(ui) {
            self.switch_mini(ctx);
        }
        if width >= 232. && self.uid != 0 {
            self.quality_menu(ui);
        }
        if width >= 142.
            && track.is_some_and(|track| !track.id.starts_with("local:"))
            && icon(ui, MICROPHONE_STAGE, "Текст песни", ink_muted())
        {
            self.open(Page::Lyrics, "Текст песни");
        }
    }

    fn player_spectrum(&mut self, ui: &Ui, r: Rect) {
        if !self.prefs.motion {
            return;
        }
        let playing = self.playing();
        let mut visible = false;
        for (amplitude, band) in self.view.spectrum.iter_mut().zip(&self.meter.spectrum) {
            let target = if playing {
                f32::from_bits(band.load(std::sync::atomic::Ordering::Relaxed)).clamp(0., 1.)
            } else {
                0.
            };
            *amplitude += (target - *amplitude) * if target > *amplitude { 0.38 } else { 0.17 };
            visible |= *amplitude > 0.003;
        }
        if !playing && !visible {
            return;
        }
        let bass = self.view.spectrum[2..8].iter().copied().fold(0., f32::max);
        let bars = ((r.width() / 8.).round() as usize).clamp(16, 64);
        let step = r.width() / bars as f32;
        for i in 0..bars {
            let distance = ((i as f32 + 0.5) / bars as f32 * 2. - 1.).abs();
            let band = distance * (self.view.spectrum.len() - 1) as f32;
            let lower = band.floor() as usize;
            let upper = (lower + 1).min(self.view.spectrum.len() - 1);
            let amplitude = egui::lerp(
                self.view.spectrum[lower]..=self.view.spectrum[upper],
                band.fract(),
            );
            let center_bass = bass * (1. - distance * 3.5).clamp(0., 1.);
            let height = amplitude.max(center_bass).sqrt() * (r.height() * 0.66);
            if height > 0.5 {
                let x = r.left() + i as f32 * step;
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        pos2(x, r.bottom() - height),
                        vec2((step - 2.).max(1.), height),
                    ),
                    0.,
                    Color32::from_gray(19),
                );
            }
        }
        ui.ctx().request_repaint_after(Duration::from_millis(32));
    }
}

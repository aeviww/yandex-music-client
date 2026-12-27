use super::*;

fn bar(ui: &mut Ui, w: f32, value: f32, c: Color32) -> Option<f32> {
    bar_impl(ui, w, value, c, false)
}
pub(super) fn seek_bar(ui: &mut Ui, w: f32, value: f32, c: Color32) -> Option<f32> {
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
                                    .color(MUTED),
                            )
                            .truncate(),
                        );
                        let width = (ui.available_width() - 32.).max(1.);
                        if let Some(value) =
                            seek_bar(ui, width, position as f32 / duration.max(1) as f32, accent)
                        {
                            if duration > 0 {
                                self.seek_to((value * duration as f32) as i64);
                            }
                        }
                        label(ui, clock(duration), 11., false, MUTED);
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
            label(ui, "Ничего не играет", 13., false, DIM);
            return;
        };
        let cover = self.cover(ui, track.cover_url.as_deref(), 48., false);
        if cover.clicked() {
            self.fullscreen();
        }
        if self.prefs.censor && media::censor_available(&track.id) {
            cover.context_menu(|ui| self.censor_menu(ui, track));
        }
        ui.add_space(5.);
        let reactions = !track.id.starts_with("local:") && ui.available_width() >= 124.;
        let reserve = if reactions { 67. } else { 0. };
        ui.allocate_ui_with_layout(
            vec2((ui.available_width() - reserve).max(1.), 42.),
            Layout::top_down(Align::Min),
            |ui| {
                self.links(ui, track, 13., 12.);
                if self.prefs.censor_badge && self.player.stream_label == "FckCensorData" {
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
                if liked { accent } else { DIM },
            ) {
                self.rate(track.id.clone(), false);
            }
            if icon(ui, THUMBS_DOWN, "Не нравится", DIM) {
                self.rate(track.id.clone(), true);
            }
        }
    }

    fn player_transport(&mut self, ui: &mut Ui, accent: Color32) {
        ui.spacing_mut().item_spacing.x = 9.;
        if icon(
            ui,
            SHUFFLE,
            "Перемешать",
            if self.player.shuffle { accent } else { MUTED },
        ) {
            self.player.shuffle ^= true;
        }
        if icon(ui, SKIP_BACK_FILL, "Предыдущий трек", DIM) {
            self.play(self.player.index.saturating_sub(1));
        }
        let symbol = if self.player.loading {
            DOTS_THREE
        } else if self.playing() {
            PAUSE_FILL
        } else {
            PLAY_FILL
        };
        let label = if self.playing() {
            "Пауза"
        } else {
            "Воспроизвести"
        };
        let glyph = if accent == Color32::from_rgb(255, 40, 133) {
            WHITE
        } else {
            accent_text(accent)
        };
        let play = btn(ui, symbol, 32., 32., accent, glyph, 18.).on_hover_text(label);
        play.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, label));
        if play.clicked() {
            self.toggle();
        }
        if icon(ui, SKIP_FORWARD_FILL, "Следующий трек", DIM) {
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
                MUTED
            },
        ) {
            self.player.repeat = (self.player.repeat + 1) % 3;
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
            MUTED,
        ) {
            self.player.muted ^= true;
            self.volume();
        }
        if self.uid != 0
            && icon(
                ui,
                QUEUE,
                "Очередь",
                if self.view.drawer { accent } else { MUTED },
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
            && icon(ui, MICROPHONE_STAGE, "Текст песни", MUTED)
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
        let step = (r.width() / 64.).max(4.);
        for i in 0..64 {
            let band = (i.min(63 - i)).min(self.view.spectrum.len() - 1);
            let height = self.view.spectrum[band].sqrt() * (r.height() * 0.62);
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

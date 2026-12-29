use super::*;

fn bar(ui: &mut Ui, w: f32, value: f32, c: Color32) -> (Option<f32>, Response) {
    bar_impl(ui, w, value, c, false)
}
fn seek_bar(ui: &mut Ui, w: f32, value: f32, c: Color32) -> Option<f32> {
    bar_impl(ui, w, value, c, true).0
}
fn bar_impl(ui: &mut Ui, w: f32, value: f32, c: Color32, seek: bool) -> (Option<f32>, Response) {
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
    let out = if !seek || response.clicked() || response.drag_stopped() {
        pointer
    } else {
        None
    };
    (out, response)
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
        let percent = (self.prefs.volume.clamp(0., 1.) * 100.).round() as u32;
        let tip = if self.player.muted {
            format!("Без звука · {percent}%")
        } else {
            format!("Громкость: {percent}%")
        };
        let show_percent = width >= 260.;
        let bar_width = if show_percent {
            (width - 210.).clamp(46., 74.)
        } else {
            (width - 118.).clamp(34., 74.)
        };
        let popup_id = ui.make_persistent_id("player_volume_popup");
        let draft_id = popup_id.with("draft");
        let was_open_id = popup_id.with("open");
        let mut anchor = None;
        let mut open_toggle = false;
        let mut wheel_hovered = false;
        if show_percent {
            let (rect, res) = ui.allocate_exact_size(vec2(32., 24.), Sense::click());
            let is_open = ui.memory(|m| m.is_popup_open(popup_id));
            let color = if res.hovered() || is_open {
                ink()
            } else if self.player.muted {
                ink_muted()
            } else {
                ink_dim()
            };
            ui.painter().text(
                rect.right_center(),
                Align2::RIGHT_CENTER,
                format!("{percent}%"),
                font(11., false),
                color,
            );
            let res = res
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(if self.player.muted {
                    "Без звука · нажмите для точного ввода"
                } else {
                    "Нажмите для точного ввода"
                });
            if res.clicked() {
                open_toggle = true;
            }
            wheel_hovered |= res.hovered();
            anchor = Some(res);
        }
        let (vol, slider) = bar(
            ui,
            bar_width,
            if self.player.muted {
                0.
            } else {
                self.prefs.volume
            },
            accent,
        );
        if let Some(value) = vol {
            self.player.muted = false;
            self.prefs.volume = value;
            self.volume();
        }
        let slider = if show_percent {
            slider
        } else {
            slider.on_hover_text(format!("{tip}\nПКМ или двойной клик — точный ввод"))
        };
        if slider.secondary_clicked() || slider.double_clicked() {
            open_toggle = true;
        }
        wheel_hovered |= slider.hovered();
        let speaker = btn(
            ui,
            if self.player.muted {
                SPEAKER_SLASH
            } else {
                SPEAKER_HIGH
            },
            30.,
            30.,
            Color32::TRANSPARENT,
            ink_muted(),
            17.,
        )
        .on_hover_text(match (show_percent, self.player.muted) {
            (true, true) => "Включить звук".to_string(),
            (true, false) => "Выключить звук".to_string(),
            (false, true) => format!("Включить звук · {percent}%"),
            (false, false) => format!("Выключить звук · {percent}%"),
        });
        if speaker.clicked() {
            self.player.muted ^= true;
            self.volume();
        }
        wheel_hovered |= speaker.hovered();
        if wheel_hovered {
            let (scroll, shift) = ui.input(|i| (i.raw_scroll_delta.y, i.modifiers.shift));
            if scroll != 0. {
                let step = if shift { 0.01 } else { 0.05 };
                self.prefs.volume = (self.prefs.volume + (scroll / 50.) * step).clamp(0., 1.);
                self.player.muted = false;
                self.volume();
            }
        }
        let popup_anchor = anchor.unwrap_or(slider);
        if open_toggle {
            ui.memory_mut(|m| m.toggle_popup(popup_id));
        }
        let is_open = ui.memory(|m| m.is_popup_open(popup_id));
        let was_open = ui.data(|d| d.get_temp::<bool>(was_open_id)).unwrap_or(false);
        if is_open && !was_open {
            ui.data_mut(|d| {
                d.insert_temp(draft_id, percent.to_string());
                d.insert_temp(was_open_id, true);
            });
        } else if !is_open && was_open {
            ui.data_mut(|d| d.insert_temp(was_open_id, false));
        }
        egui::popup::popup_above_or_below_widget(
            ui,
            popup_id,
            &popup_anchor,
            egui::AboveOrBelow::Above,
            egui::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.set_min_width(136.);
                let mut draft = ui
                    .data(|d| d.get_temp::<String>(draft_id))
                    .unwrap_or_else(|| percent.to_string());
                ui.horizontal(|ui| {
                    label(ui, "Громкость", 12., false, ink_dim());
                    let edit = ui.add(
                        TextEdit::singleline(&mut draft)
                            .desired_width(40.)
                            .horizontal_align(Align::RIGHT),
                    );
                    label(ui, "%", 12., false, ink_dim());
                    if !was_open {
                        edit.request_focus();
                        let mut state =
                            egui::TextEdit::load_state(ui.ctx(), edit.id).unwrap_or_default();
                        let len = draft.chars().count();
                        state
                            .cursor
                            .set_char_range(Some(egui::text::CCursorRange::two(
                                egui::text::CCursor::new(0),
                                egui::text::CCursor::new(len),
                            )));
                        state.store(ui.ctx(), edit.id);
                    }
                    if edit.changed() {
                        draft.retain(|ch| ch.is_ascii_digit());
                        if draft.len() > 3 {
                            draft.truncate(3);
                        }
                        if let Ok(v) = draft.parse::<u32>() {
                            let clamped = v.min(100);
                            if clamped != v {
                                draft = clamped.to_string();
                            }
                            self.prefs.volume = clamped as f32 / 100.;
                            self.player.muted = false;
                            self.volume();
                        }
                    }
                    if ui.input(|i| i.key_pressed(Key::Enter)) {
                        if let Ok(v) = draft.trim().parse::<u32>() {
                            self.prefs.volume = v.min(100) as f32 / 100.;
                            self.player.muted = false;
                            self.volume();
                        }
                        ui.memory_mut(|m| m.close_popup());
                    } else if ui.input(|i| i.key_pressed(Key::Escape)) {
                        ui.memory_mut(|m| m.close_popup());
                    }
                });
                ui.data_mut(|d| d.insert_temp(draft_id, draft));
            },
        );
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
        let gain = if self.player.muted {
            0.
        } else {
            self.prefs.volume.clamp(0., 1.)
        };
        let dt = ui.input(|i| i.stable_dt.clamp(0.001, 0.08));
        let attack = 1. - (1. - 0.42_f32).powf(dt * 60.);
        let release = 1. - (1. - 0.08_f32).powf(dt * 60.);
        let mut visible = false;
        for (amplitude, band) in self.view.spectrum.iter_mut().zip(&self.meter.spectrum) {
            let target = if playing {
                let raw =
                    f32::from_bits(band.load(std::sync::atomic::Ordering::Relaxed)).clamp(0., 1.);
                raw * raw * gain
            } else {
                0.
            };
            *amplitude += (target - *amplitude) * if target > *amplitude { attack } else { release };
            visible |= *amplitude > 0.002;
        }
        if !playing && !visible {
            return;
        }
        let bars = ((r.width() / 16.).round() as usize).clamp(24, 72);
        let gap = 2.;
        let bar_w = ((r.width() - gap * (bars - 1) as f32) / bars as f32).max(1.);
        let fg = ink();
        let last = (self.view.spectrum.len() - 1) as f32;
        for i in 0..bars {
            let band = i as f32 / (bars - 1).max(1) as f32 * last;
            let lower = band.floor() as usize;
            let upper = (lower + 1).min(self.view.spectrum.len() - 1);
            let amplitude = egui::lerp(
                self.view.spectrum[lower]..=self.view.spectrum[upper],
                band.fract(),
            );
            if amplitude <= 0.002 {
                continue;
            }
            let height = (amplitude * r.height()).max(2.);
            let x = r.left() + i as f32 * (bar_w + gap);
            let alpha = (0.04 + amplitude * 0.17).clamp(0., 1.);
            ui.painter().rect_filled(
                Rect::from_min_size(pos2(x, r.bottom() - height), vec2(bar_w, height)),
                0.,
                fg.gamma_multiply(alpha),
            );
        }
        ui.ctx().request_repaint_after(Duration::from_millis(16));
    }
}

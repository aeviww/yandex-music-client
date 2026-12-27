use super::*;
impl App {
    pub(super) fn switch_mini(&mut self, ctx: &Context) {
        let work = self.mini_work_area(ctx);
        let cmd = |v| ctx.send_viewport_cmd(v);
        let (size, mini) = if let Some(size) = self.view.full_size.take() {
            cmd(ViewportCommand::WindowLevel(WindowLevel::Normal));
            cmd(ViewportCommand::MinInnerSize(vec2(880., 560.)));
            (size, false)
        } else {
            self.view.full_size = Some(ctx.screen_rect().size());
            cmd(ViewportCommand::Maximized(false));
            cmd(ViewportCommand::MinInnerSize(vec2(350., 140.)));
            if self.prefs.mini_top {
                cmd(ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
            }
            (vec2(self.prefs.mini_width, 152.), true)
        };
        let size = work.map_or(size, |area| size.min(area.size()));
        cmd(ViewportCommand::InnerSize(size));
        if let Some(area) = work {
            let position = if mini {
                (area.max - size - Vec2::splat(12.)).max(area.min)
            } else {
                area.center() - size / 2.
            };
            cmd(ViewportCommand::OuterPosition(position));
        }
    }

    fn mini_work_area(&self, ctx: &Context) -> Option<Rect> {
        #[cfg(windows)]
        if let Some([left, top, right, bottom]) = self.tray.monitor_work_area() {
            let scale = ctx.pixels_per_point();
            return Some(Rect::from_min_max(
                pos2(left as f32 / scale, top as f32 / scale),
                pos2(right as f32 / scale, bottom as f32 / scale),
            ));
        }
        ctx.input(|i| i.viewport().monitor_size)
            .map(|size| Rect::from_min_size(Pos2::ZERO, size))
    }

    pub(super) fn mini(&mut self, ctx: &Context) {
        let track = self.current().cloned().unwrap_or_default();
        let color = self.accent();
        CentralPanel::default()
            .frame(panel().inner_margin(Margin::symmetric(12, 10)))
            .show(ctx, |ui| {
                if self.prefs.mini_wave {
                    let rect = ctx.screen_rect();
                    self.backdrop(ui, rect);
                    ui.painter()
                        .rect_filled(rect, 0., Color32::from_black_alpha(155));
                }
                ui.horizontal(|ui| {
                    if self
                        .cover(ui, track.cover_url.as_deref(), 38., false)
                        .double_clicked()
                    {
                        self.switch_mini(ctx)
                    }
                    let width = (ui.available_width() - 84.).max(1.);
                    let meta = ui.allocate_ui_with_layout(
                        vec2(width, 38.),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_min_width(width);
                            label(
                                ui,
                                if track.title.is_empty() {
                                    "mashiro"
                                } else {
                                    &track.title
                                },
                                13.,
                                true,
                                ink(),
                            );
                            label(ui, artist(&track), 11.5, false, ink_dim());
                        },
                    );
                    let drag = ui.interact(
                        meta.response.rect,
                        ui.id().with("dragmini"),
                        Sense::click_and_drag(),
                    );
                    if drag.drag_started() {
                        ctx.send_viewport_cmd(ViewportCommand::StartDrag)
                    }
                    if drag.double_clicked()
                        || icon(ui, ARROWS_OUT_SIMPLE, "Вернуться в плеер", ink_dim())
                    {
                        self.switch_mini(ctx)
                    }
                    if icon(ui, X, "Закрыть", ink_dim()) {
                        ctx.send_viewport_cmd(ViewportCommand::Close)
                    }
                });
                ui.add_space((ui.available_height() - 76.).max(0.) / 2.);
                let duration = track.duration_ms.unwrap_or_default();
                let pos = self.pos();
                ui.horizontal(|ui| {
                    label(ui, clock(pos), 11., false, ink_dim());
                    self.transport_seek(ui, ui.available_width() - 45., pos, duration);
                    label(ui, clock(duration), 11., false, ink_dim());
                });
                ui.add_space(7.);
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - 220.) / 2.);
                    if icon(
                        ui,
                        SHUFFLE,
                        "Перемешать",
                        if self.player.shuffle { color } else { ink_dim() },
                    ) {
                        self.player.shuffle ^= true
                    }
                    if icon(ui, SKIP_BACK_FILL, "Назад", ink()) {
                        self.play(self.player.index.saturating_sub(1))
                    }
                    self.transport_play(ui, color, 36.);
                    if icon(ui, SKIP_FORWARD_FILL, "Далее", ink()) {
                        self.next(false)
                    }
                    if icon(
                        ui,
                        REPEAT,
                        "Повтор",
                        if self.player.repeat > 0 { color } else { ink_dim() },
                    ) {
                        self.player.repeat = (self.player.repeat + 1) % 3
                    }
                    if icon(
                        ui,
                        if self.player.muted {
                            SPEAKER_SLASH
                        } else {
                            SPEAKER_HIGH
                        },
                        "Звук",
                        ink_dim(),
                    ) {
                        self.player.muted ^= true;
                        self.volume()
                    }
                });
            });
    }
    pub(super) fn resume_card(&mut self, ui: &mut Ui, fallback: Option<&Play>, height: f32) {
        let current = self.current().cloned();
        let fallback = fallback.filter(|_| current.is_none());
        let Some(t) = current.or_else(|| {
            fallback.map(|p| TrackDto {
                id: p.id.clone(),
                title: p.title.clone(),
                artists: vec![ArtistDto {
                    id: p.artist_id.clone(),
                    name: p.by.clone(),
                    cover_url: None,
                }],
                album_id: p.album_id.clone(),
                cover_url: p.cover.clone(),
                ..Default::default()
            })
        }) else {
            return;
        };
        let resume = |app: &mut App| {
            if let Some(play) = fallback {
                app.play_recent(play);
            } else {
                app.toggle();
            }
        };
        let width = ui.available_width();
        let size = (width * 0.40).min(height).clamp(44., 142.);
        ui.allocate_ui_with_layout(
            vec2(width, height),
            Layout::left_to_right(Align::Center),
            |ui| {
                let cover = self.cover(ui, t.cover_url.as_deref(), size, false);
                let fade = ui.ctx().animate_bool_with_time(
                    cover.id.with("feature"),
                    cover.hovered(),
                    ui.style().animation_time,
                );
                let symbol = if self.playing() {
                    PAUSE_FILL
                } else {
                    PLAY_FILL
                };
                ui.painter().rect_filled(
                    cover.rect,
                    9.,
                    Color32::from_black_alpha((102. * fade) as u8),
                );
                ui.painter().text(
                    cover.rect.center(),
                    Align2::CENTER_CENTER,
                    symbol,
                    font(30., false),
                    ink().gamma_multiply(fade),
                );
                if cover.clicked() {
                    resume(self)
                }
                ui.add_space(10.);
                ui.allocate_ui_with_layout(
                    vec2((width - size - 16.).max(1.), 86.),
                    Layout::top_down(Align::Min),
                    |ui| {
                        self.links(ui, &t, 21., 13.);
                        ui.add_space(10.);
                        let text = if self.playing() {
                            "Пауза"
                        } else {
                            "Продолжить"
                        };
                        let title = format!("{symbol}  {text}");
                        let width = f32::min(
                            if self.playing() { 84. } else { 120. },
                            ui.available_width(),
                        );
                        let (rect, response) =
                            ui.allocate_exact_size(vec2(width, 32.), Sense::click());
                        let fill = if response.hovered() || response.has_focus() {
                            Color32::from_gray(224)
                        } else {
                            ink()
                        };
                        ui.painter().rect_filled(rect, 16., fill);
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            title,
                            font(12., true),
                            Color32::BLACK,
                        );
                        response
                            .widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, text));
                        if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                            resume(self)
                        }
                    },
                );
            },
        );
    }
}

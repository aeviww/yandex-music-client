use super::*;
impl App {
    pub(super) fn switch_mini(&mut self, ctx: &Context) {
        let cmd = |v| ctx.send_viewport_cmd(v);
        if let Some(size) = self.view.full_size.take() {
            cmd(ViewportCommand::WindowLevel(WindowLevel::Normal));
            cmd(ViewportCommand::MinInnerSize(vec2(880., 560.)));
            cmd(ViewportCommand::InnerSize(size));
            if self.view.was_maximized {
                cmd(ViewportCommand::Maximized(true))
            }
        } else {
            self.view.full_size = Some(ctx.screen_rect().size());
            self.view.was_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            cmd(ViewportCommand::Maximized(false));
            cmd(ViewportCommand::MinInnerSize(vec2(350., 140.)));
            cmd(ViewportCommand::InnerSize(vec2(
                self.prefs.mini_width,
                152.,
            )));
            if self.prefs.mini_top {
                cmd(ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop))
            }
        }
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
                                WHITE,
                            );
                            label(ui, artist(&track), 11.5, false, DIM);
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
                    if drag.double_clicked() || icon(ui, SQUARE, "Вернуться в плеер", DIM)
                    {
                        self.switch_mini(ctx)
                    }
                    if icon(ui, X, "Закрыть", DIM) {
                        ctx.send_viewport_cmd(ViewportCommand::Close)
                    }
                });
                ui.add_space((ui.available_height() - 76.).max(0.) / 2.);
                let duration = track.duration_ms.unwrap_or_default();
                let pos = self.pos();
                ui.horizontal(|ui| {
                    label(ui, clock(pos), 11., false, DIM);
                    if let Some(f) = seek_bar(
                        ui,
                        ui.available_width() - 45.,
                        pos as f32 / duration.max(1) as f32,
                        color,
                    ) {
                        self.seek_to((duration as f32 * f) as i64);
                    }
                    label(ui, clock(duration), 11., false, DIM);
                });
                ui.add_space(7.);
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - 220.) / 2.);
                    if icon(
                        ui,
                        SHUFFLE,
                        "Перемешать",
                        if self.player.shuffle { color } else { DIM },
                    ) {
                        self.player.shuffle ^= true
                    }
                    if icon(ui, SKIP_BACK_FILL, "Назад", WHITE) {
                        self.play(self.player.index.saturating_sub(1))
                    }
                    if btn(
                        ui,
                        if self.playing() {
                            PAUSE_FILL
                        } else {
                            PLAY_FILL
                        },
                        36.,
                        36.,
                        color,
                        Color32::BLACK,
                        18.,
                    )
                    .clicked()
                    {
                        self.toggle()
                    }
                    if icon(ui, SKIP_FORWARD_FILL, "Далее", WHITE) {
                        self.next(false)
                    }
                    if icon(
                        ui,
                        REPEAT,
                        "Повтор",
                        if self.player.repeat > 0 { color } else { DIM },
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
                        DIM,
                    ) {
                        self.player.muted ^= true;
                        self.volume()
                    }
                });
            });
    }
    pub(super) fn feature(&mut self, ui: &mut Ui) {
        let Some(t) = self.current().cloned() else {
            self.wave(ui);
            return;
        };
        let size = (ui.ctx().screen_rect().height() * 0.19).min(142.);
        let width = (ui.available_width() - 16.) / 2.;
        ui.allocate_ui_with_layout(
            vec2(width, size),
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
                    WHITE.gamma_multiply(fade),
                );
                if cover.clicked() {
                    self.fullscreen()
                }
                ui.add_space(6.);
                ui.allocate_ui_with_layout(
                    vec2((width - size - 24.).max(100.), 98.),
                    Layout::top_down(Align::Min),
                    |ui| {
                        self.links(ui, &t, 20., 13.);
                        ui.add_space(10.);
                        if btn(
                            ui,
                            &format!(
                                "{symbol}  {}",
                                if self.playing() {
                                    "Пауза"
                                } else {
                                    "Продолжить"
                                }
                            ),
                            124.,
                            32.,
                            WHITE,
                            Color32::BLACK,
                            12.,
                        )
                        .clicked()
                        {
                            self.toggle()
                        }
                    },
                );
            },
        );
        ui.add_space(4.);
        ui.vertical(|ui| self.wave(ui));
    }
}

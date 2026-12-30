use super::*;

struct MiniLayout {
    header: Rect,
    left: Rect,
    transport: Rect,
    right: Rect,
    progress: Rect,
}

impl MiniLayout {
    fn new(content: Rect) -> Self {
        let row_y = content.center().y + 1.;
        let progress_y = content.bottom() - 16.;
        let transport =
            Rect::from_center_size(pos2(content.center().x, row_y + 5.), vec2(104., 38.));
        let side_size = 60_f32.min(((content.width() - transport.width()) / 2. - 8.).max(1.));
        let left = Rect::from_min_size(
            pos2(content.left(), transport.top()),
            vec2(side_size, transport.height()),
        );
        let right = Rect::from_min_size(
            pos2(content.right() - side_size, transport.top()),
            vec2(side_size, transport.height()),
        );
        Self {
            header: Rect::from_min_size(content.min, vec2(content.width(), 42.)),
            transport,
            left,
            right,
            progress: Rect::from_min_size(
                pos2(content.left(), progress_y),
                vec2(content.width(), 16.),
            ),
        }
    }
}

fn mini_button(ui: &mut Ui, glyph: &str, description: &str, color: Color32, enabled: bool) -> bool {
    ui.add_enabled_ui(enabled, |ui| {
        let res =
            btn(ui, glyph, 28., 28., Color32::TRANSPARENT, color, 16.).on_hover_text(description);
        res.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, description));
        res.clicked()
    })
    .inner
}

fn mini_seek(
    ui: &mut Ui,
    width: f32,
    position: i64,
    duration: i64,
    step: i64,
    accent: Color32,
) -> Option<i64> {
    let (rect, response) = ui.allocate_exact_size(
        vec2(width.max(1.), 16.),
        if duration > 0 {
            Sense::click_and_drag()
        } else {
            Sense::hover()
        },
    );
    let pointer = response
        .interact_pointer_pos()
        .map(|p| ((p.x - rect.left()) / rect.width()).clamp(0., 1.));
    let value =
        if response.is_pointer_button_down_on() || response.drag_stopped() || response.clicked() {
            pointer.unwrap_or(0.)
        } else {
            (position as f32 / duration.max(1) as f32).clamp(0., 1.)
        };
    let rail = Rect::from_center_size(rect.center(), vec2(rect.width(), 4.));
    ui.painter().rect_filled(rail, 2., divider());
    if value > 0. {
        ui.painter().rect_filled(
            Rect::from_min_size(rail.min, vec2(rail.width() * value, rail.height())),
            2.,
            accent,
        );
    }
    if duration > 0
        && (response.hovered() || response.is_pointer_button_down_on() || response.has_focus())
    {
        ui.painter().circle_filled(
            pos2(rail.left() + rail.width() * value, rail.center().y),
            4.5,
            accent,
        );
    }
    response.widget_info(|| {
        WidgetInfo::labeled(WidgetType::Slider, duration > 0, "Позиция воспроизведения")
    });
    if duration > 0 && (response.clicked() || response.drag_stopped()) {
        pointer.map(|p| (p * duration as f32) as i64)
    } else if duration > 0 && response.has_focus() {
        let delta = ui.input(|input| {
            if input.key_pressed(Key::ArrowLeft) {
                -step
            } else if input.key_pressed(Key::ArrowRight) {
                step
            } else {
                0
            }
        });
        (delta != 0).then(|| (position + delta).clamp(0, duration))
    } else {
        None
    }
}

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
        let track = self.current().cloned();
        let accent = self.accent();
        CentralPanel::default()
            .frame(
                panel()
                    .fill(surface())
                    .inner_margin(Margin::symmetric(12, 10)),
            )
            .show(ctx, |ui| {
                let content = ui.max_rect();
                let layout = MiniLayout::new(content);
                if self.prefs.mini_wave {
                    let rect = ctx.screen_rect();
                    self.backdrop(ui, rect);
                    // Tint with the current panel surface instead of a hard-coded black veil.
                    // This keeps the text legible in light as well as dark themes.
                    ui.painter()
                        .rect_filled(rect, 0., surface().gamma_multiply(0.82));
                }
                self.studio.wallpaper(ui, &self.prefs);
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(layout.header)
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 8.;
                        let cover = self.cover(
                            ui,
                            track.as_ref().and_then(|t| t.cover_url.as_deref()),
                            42.,
                            false,
                        );
                        if cover.double_clicked() {
                            self.switch_mini(ctx);
                        }
                        let width = (layout.header.width() - 42. - 2. * 28. - 3. * 8.).max(1.);
                        let meta = ui.allocate_ui_with_layout(
                            vec2(width, 42.),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(width);
                                ui.spacing_mut().item_spacing.y = 2.;
                                ui.add_space(4.);
                                let title = track
                                    .as_ref()
                                    .map(|t| t.title.as_str())
                                    .filter(|s| !s.is_empty())
                                    .unwrap_or("mashiro");
                                ui.add(
                                    Label::new(
                                        RichText::new(title).font(font(14., true)).color(ink()),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(title);
                                let subtitle = track
                                    .as_ref()
                                    .map(artist)
                                    .filter(|s| !s.trim().is_empty())
                                    .unwrap_or_else(|| "Выбери трек".into());
                                ui.add(
                                    Label::new(
                                        RichText::new(&subtitle)
                                            .font(font(11.5, false))
                                            .color(ink_dim()),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(&subtitle);
                            },
                        );
                        let drag = ui.interact(
                            meta.response.rect,
                            ui.id().with("dragmini"),
                            Sense::click_and_drag(),
                        );
                        if drag.drag_started() {
                            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                        }
                        if drag.double_clicked()
                            || mini_button(
                                ui,
                                ARROWS_OUT_SIMPLE,
                                "Обычное окно (Esc)",
                                ink_dim(),
                                true,
                            )
                        {
                            self.switch_mini(ctx);
                        }
                        if mini_button(ui, X, "Закрыть", ink_dim(), true) {
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        }
                    },
                );
                let has_track = track.is_some();
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(layout.left)
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 4.;
                        if mini_button(
                            ui,
                            SHUFFLE,
                            "Перемешать",
                            if self.player.shuffle {
                                accent
                            } else {
                                ink_dim()
                            },
                            has_track,
                        ) {
                            self.player.shuffle ^= true;
                        }
                        let repeat = if self.player.repeat == 2 {
                            REPEAT_ONCE
                        } else {
                            REPEAT
                        };
                        if mini_button(
                            ui,
                            repeat,
                            "Повтор",
                            if self.player.repeat > 0 {
                                accent
                            } else {
                                ink_dim()
                            },
                            has_track,
                        ) {
                            self.player.repeat = (self.player.repeat + 1) % 3;
                        }
                    },
                );
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(layout.transport)
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 5.;
                        if mini_button(ui, SKIP_BACK_FILL, "Предыдущий трек", ink(), has_track)
                        {
                            self.play(self.player.index.saturating_sub(1));
                        }
                        ui.add_enabled_ui(has_track, |ui| self.transport_play(ui, accent, 38.));
                        if mini_button(ui, SKIP_FORWARD_FILL, "Следующий трек", ink(), has_track)
                        {
                            self.next(false);
                        }
                    },
                );
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(layout.right)
                        .layout(Layout::right_to_left(Align::Center)),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 4.;
                        let volume = if self.player.muted {
                            SPEAKER_SLASH
                        } else {
                            SPEAKER_HIGH
                        };
                        if mini_button(
                            ui,
                            volume,
                            "Громкость / без звука",
                            if self.player.muted { accent } else { ink_dim() },
                            has_track,
                        ) {
                            self.player.muted ^= true;
                            self.volume();
                        }
                        let rating_available = track.as_ref().is_some_and(|t| {
                            self.uid > 0
                                && !t.id.is_empty()
                                && !t.id.starts_with("local:")
                                && !t.id.starts_with("neuro:")
                                && !crate::together::is_room_file(&t.id)
                        });
                        let liked = track.as_ref().is_some_and(|t| self.liked.contains(&t.id));
                        if mini_button(
                            ui,
                            if liked { HEART_FILL } else { HEART },
                            if liked {
                                "Убрать из «Мне нравится»"
                            } else {
                                "Мне нравится"
                            },
                            if liked { accent } else { ink_dim() },
                            rating_available,
                        ) {
                            if let Some(t) = &track {
                                self.rate(t.id.clone(), false);
                            }
                        }
                    },
                );
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(layout.progress)
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 8.;
                        let total = track
                            .as_ref()
                            .and_then(|t| t.duration_ms)
                            .unwrap_or_default();
                        let position = self.pos().clamp(0, total.max(0));
                        let elapsed = clock(position);
                        let duration = clock(total);
                        let time_font = font(10.5, false);
                        let time_width = ui
                            .painter()
                            .layout_no_wrap(elapsed.clone(), time_font.clone(), ink_dim())
                            .size()
                            .x
                            .max(
                                ui.painter()
                                    .layout_no_wrap(duration.clone(), time_font.clone(), ink_dim())
                                    .size()
                                    .x,
                            )
                            .max(28.);
                        ui.allocate_ui_with_layout(
                            vec2(time_width, 16.),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.label(
                                    RichText::new(elapsed)
                                        .font(time_font.clone())
                                        .color(ink_dim()),
                                );
                            },
                        );
                        let width = (layout.progress.width() - 2. * time_width - 16.).max(1.);
                        if self.track_loading() || self.studio.design(&self.prefs).is_some() {
                            self.transport_seek(ui, width, position, total);
                        } else if let Some(progress) = mini_seek(ui, width, position, total, self.prefs.seek_step(), accent)
                        {
                            self.seek_to(progress);
                        }
                        ui.allocate_ui_with_layout(
                            vec2(time_width, 16.),
                            Layout::right_to_left(Align::Center),
                            |ui| {
                                ui.label(RichText::new(duration).font(time_font).color(ink_dim()));
                            },
                        );
                    },
                );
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

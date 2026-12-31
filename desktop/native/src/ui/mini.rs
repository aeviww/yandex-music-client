use super::*;

pub(super) const MINI_HEIGHT: f32 = 118.;

fn mini_button(ui: &mut Ui, glyph: &str, description: &str, color: Color32, enabled: bool) -> bool {
    ui.add_enabled_ui(enabled, |ui| {
        let res =
            btn(ui, glyph, 26., 26., Color32::TRANSPARENT, color, 15.).on_hover_text(description);
        res.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, description));
        res.clicked()
    })
    .inner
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
            cmd(ViewportCommand::MinInnerSize(vec2(350., MINI_HEIGHT)));
            if self.prefs.mini_top {
                cmd(ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
            }
            (vec2(self.prefs.mini_width, MINI_HEIGHT), true)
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
        CentralPanel::default()
            .frame(panel().fill(background()).inner_margin(10))
            .show(ctx, |ui| {
                let content = ui.max_rect();
                self.mini_background(ui, ctx.screen_rect(), track.as_ref());
                let side = content.height();
                let art = Rect::from_min_size(content.min, Vec2::splat(side));
                let mut left = ui.new_child(UiBuilder::new().id_salt("art").max_rect(art));
                let cover = self.cover(&mut left, track.as_ref().and_then(|t| t.cover_url.as_deref()), side, false);
                if cover.double_clicked() {
                    self.switch_mini(ctx);
                } else if cover.drag_started() {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
                let body = Rect::from_min_max(pos2(art.right() + 12., content.top()), content.max);
                let row = |top: f32, height: f32| Rect::from_min_size(pos2(body.left(), body.top() + top), vec2(body.width(), height));
                self.mini_title(ui, ctx, row(0., 36.), track.as_ref());
                self.mini_controls(ui, row(40., 36.), track.as_ref());
                self.mini_timeline(ui, row(side - 16., 16.), track.as_ref());
            });
    }

    /// Colours of the cover fade out to the right, with the wave over them if it is on.
    fn mini_background(&mut self, ui: &mut Ui, rect: Rect, track: Option<&TrackDto>) {
        let colors = track.and_then(|t| t.cover_url.as_ref()).and_then(|url| self.palettes.get(url)).copied();
        if let Some(colors) = colors {
            let tone = |i: usize, share: f32| {
                let [r, g, b] = colors[i];
                blend(background(), Color32::from_rgb(r as u8, g as u8, b as u8), share)
            };
            let mut mesh = egui::Mesh::default();
            for (x, top, bottom) in [(0., tone(0, 0.5), tone(1, 0.4)), (0.45, tone(0, 0.26), tone(1, 0.2)), (1., tone(2, 0.1), background())] {
                let x = egui::lerp(rect.left()..=rect.right(), x);
                mesh.colored_vertex(pos2(x, rect.top()), top);
                mesh.colored_vertex(pos2(x, rect.bottom()), bottom);
            }
            for i in [0, 2] {
                mesh.add_triangle(i, i + 1, i + 2);
                mesh.add_triangle(i + 1, i + 2, i + 3);
            }
            ui.painter().add(mesh);
        }
        if self.prefs.mini_wave {
            let mut wave = ui.new_child(UiBuilder::new().max_rect(rect));
            self.backdrop(&mut wave, rect);
            // Text stays readable in light and in dark themes.
            ui.painter().rect_filled(rect, 0., background().gamma_multiply(0.62));
        }
        self.studio.wallpaper(ui, &self.prefs);
    }

    fn mini_title(&mut self, ui: &mut Ui, ctx: &Context, rect: Rect, track: Option<&TrackDto>) {
        let buttons = 2. * 26. + 2.;
        let text = Rect::from_min_max(rect.min, pos2(rect.right() - buttons - 6., rect.bottom()));
        let drag = ui.interact(text, ui.id().with("dragmini"), Sense::click_and_drag());
        let title = track.map(|t| t.title.as_str()).filter(|s| !s.is_empty()).unwrap_or("mashiro");
        let by = track.map(artist).filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "Выбери трек".into());
        for (value, size, heavy, color, y) in [(title, 14.5, true, ink(), 9.), (by.as_str(), 12., false, ink_dim(), 27.)] {
            let mut job = egui::text::LayoutJob::simple_singleline(value.to_owned(), font(size, heavy), color);
            job.wrap = egui::text::TextWrapping::truncate_at_width(text.width());
            let galley = ui.painter().layout_job(job);
            ui.painter().galley(pos2(text.left(), text.top() + y - galley.size().y / 2.), galley, color);
        }
        if drag.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            self.switch_mini(ctx);
        }
        drag.on_hover_text(format!("{title}\n{by}"));
        let at = Rect::from_min_size(pos2(rect.right() - buttons, rect.top() - 3.), vec2(buttons, 26.));
        ui.scope_builder(UiBuilder::new().max_rect(at).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 2.;
            if mini_button(ui, ARROWS_OUT_SIMPLE, "Обычное окно (Esc)", ink_dim(), true) {
                self.switch_mini(ctx);
            }
            if mini_button(ui, X, "Закрыть", ink_dim(), true) {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        });
    }

    fn mini_controls(&mut self, ui: &mut Ui, rect: Rect, track: Option<&TrackDto>) {
        let accent = self.accent();
        let lit = |on: bool| if on { accent } else { ink_dim() };
        let has_track = track.is_some();
        let can_rate = track.is_some_and(|t| {
            self.uid > 0
                && !t.id.is_empty()
                && !t.id.starts_with("local:")
                && !t.id.starts_with("neuro:")
                && !crate::together::is_room_file(&t.id)
        });
        let liked = track.is_some_and(|t| self.liked.contains(&t.id));
        // Six small buttons and the big one share the width evenly.
        let gap = ((rect.width() - 6. * 26. - 36.) / 6.).clamp(0., 14.);
        ui.scope_builder(UiBuilder::new().max_rect(rect).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = gap;
            let (glyph, tip) = if liked { (HEART_FILL, "Убрать из «Мне нравится»") } else { (HEART, "Мне нравится") };
            if mini_button(ui, glyph, tip, lit(liked), can_rate) {
                if let Some(t) = track {
                    self.rate(t.id.clone(), false);
                }
            }
            if mini_button(ui, SHUFFLE, "Перемешать", lit(self.player.shuffle), has_track) {
                self.player.shuffle ^= true;
            }
            if mini_button(ui, SKIP_BACK_FILL, "Предыдущий трек", ink(), has_track) {
                self.play(self.player.index.saturating_sub(1));
            }
            ui.add_enabled_ui(has_track, |ui| self.transport_play(ui, accent, 36.));
            if mini_button(ui, SKIP_FORWARD_FILL, "Следующий трек", ink(), has_track) {
                self.next(false);
            }
            let repeat = if self.player.repeat == 2 { REPEAT_ONCE } else { REPEAT };
            if mini_button(ui, repeat, "Повтор", lit(self.player.repeat > 0), has_track) {
                self.player.repeat = (self.player.repeat + 1) % 3;
            }
            let volume = if self.player.muted { SPEAKER_SLASH } else { SPEAKER_HIGH };
            if mini_button(ui, volume, "Без звука", lit(self.player.muted), has_track) {
                self.player.muted ^= true;
                self.volume();
            }
        });
    }

    fn mini_timeline(&mut self, ui: &mut Ui, rect: Rect, track: Option<&TrackDto>) {
        let total = track.and_then(|t| t.duration_ms).unwrap_or_default();
        let position = self.pos().clamp(0, total.max(0));
        let face = font(11., false);
        let time = |ui: &Ui, ms: i64| ui.painter().layout_no_wrap(clock(ms), face.clone(), ink_dim());
        let (now, end) = (time(ui, position), time(ui, total));
        let side = now.size().x.max(end.size().x).max(26.);
        let y = |g: &Arc<egui::Galley>| rect.center().y - g.size().y / 2.;
        ui.painter().galley(pos2(rect.left(), y(&now)), now, ink_dim());
        ui.painter().galley(pos2(rect.right() - end.size().x, y(&end)), end, ink_dim());
        let rail = rect.shrink2(vec2(side + 8., 0.));
        ui.scope_builder(UiBuilder::new().max_rect(rail).layout(Layout::left_to_right(Align::Center)), |ui| {
            self.transport_seek(ui, rail.width().max(1.), position, total);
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
                            blend(ink(), background(), 0.12)
                        } else {
                            ink()
                        };
                        ui.painter().rect_filled(rect, 16., fill);
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            title,
                            font(12., true),
                            background(),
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

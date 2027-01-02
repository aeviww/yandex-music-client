use super::*;

impl App {
    pub(super) fn open_station(&mut self, id: String, name: &str) {
        if !self.view.stations.iter().any(|(station, _)| station == &id) {
            self.view.stations.push((id.clone(), name.into()));
        }
        self.view.station = id;
        self.open(Page::Wave, "Моя волна");
        self.auto_wave = true;
    }

    pub(super) fn wave_options(&mut self, ui: &mut Ui) {
        let accent = self.accent();
        let Some(info) = self.content.station.as_mut() else {
            return;
        };
        heading(ui, "Настроить волну");
        let mut previous = (
            info.language.clone(),
            info.mood_energy.clone(),
            info.diversity.clone(),
        );
        let mut changed = false;
        for (title, options, choice) in [
            ("Настроение", &info.moods, &mut info.mood_energy),
            ("Разнообразие", &info.diversities, &mut info.diversity),
            ("Язык", &info.languages, &mut info.language),
        ] {
            if options.is_empty() {
                continue;
            }
            ui.add_space(8.);
            label(ui, title, 12., false, ink_dim());
            ui.add_space(3.);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6., 6.);
                for option in options {
                    let selected = choice.as_ref() == Some(&option.value);
                    let width = ui
                        .painter()
                        .layout_no_wrap(option.name.clone(), font(12., false), ink())
                        .size()
                        .x
                        + 16.;
                    let resp = btn(
                        ui,
                        &option.name,
                        width,
                        30.,
                        if selected {
                            blend(surface(), accent, 0.13)
                        } else {
                            surface()
                        },
                        if selected { accent } else { ink_dim() },
                        12.,
                    );
                    if resp.clicked() {
                        *choice = Some(option.value.clone());
                        changed = true
                    }
                }
            });
        }
        if changed {
            let (lang, mood, div) = (
                info.language.clone(),
                info.mood_energy.clone(),
                info.diversity.clone(),
            );
            let api = self.api.clone();
            let rev = self.rev;
            let station = self.view.station.clone();
            // Combine quick option changes into one request with the original snapshot.
            if let Some(i) = self
                .view
                .pending_actions
                .iter()
                .position(|p| p.wave_rev == Some(rev))
            {
                self.finish_action(i, false);
                if let Some(info) = self.content.station.as_mut() {
                    previous = (
                        info.language.clone(),
                        info.mood_energy.clone(),
                        info.diversity.clone(),
                    );
                    info.language.clone_from(&lang);
                    info.mood_energy.clone_from(&mood);
                    info.diversity.clone_from(&div);
                }
            }
            self.mutation(
                "Настройки волны изменены",
                undo::Artwork::Wave(self.station_name().to_owned()),
                move |app| {
                    if app.rev == rev {
                        if let Some(info) = app.content.station.as_mut() {
                            (info.language, info.mood_energy, info.diversity) = previous;
                        }
                    }
                },
                async move {
                    api.set_station_settings(
                        &station,
                        lang.as_deref(),
                        mood.as_deref(),
                        div.as_deref(),
                    )
                    .await
                },
                move |a, r| {
                    if a.rev == rev {
                        match r {
                            Ok(_) => a.reload_wave_settings(),
                            Err(e) => a.error = e,
                        }
                    }
                },
            );
            if self.prefs.undo_actions {
                if let Some(action) = self.view.pending_actions.last_mut() {
                    action.wave_rev = Some(rev);
                }
            }
        }
    }
    pub(super) fn wave(&mut self, ui: &mut Ui) {
        let height = (ui.ctx().screen_rect().height() * 0.36).clamp(220., 370.);
        self.wave_panel(ui, height, false, None);
    }

    pub(super) fn home_wave(&mut self, ui: &mut Ui, height: f32, artwork: Option<&str>) {
        self.wave_panel(ui, height, true, artwork);
    }

    fn wave_panel(&mut self, ui: &mut Ui, height: f32, home: bool, artwork: Option<&str>) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let fx = self.prefs.design().effects.active(self.prefs.motion);
        self.backdrop_with_artwork(ui, r, artwork);
        fx.hero(ui, r);
        let name = if home {
            "Моя волна".to_owned()
        } else {
            self.station_name().to_owned()
        };
        let center = r.center() - vec2(0., if home { 0. } else { 8. });
        let size = if home { 24. } else { 32. };
        let title = format!(
            "{} {}",
            if self.playing() && self.player.wave.is_some() {
                if home { WAVE_SINE } else { PAUSE_FILL }
            } else {
                PLAY_FILL
            },
            name
        );
        let has_theme = !home && self.view.station != "user:onyourwave";
        let close_width = if has_theme { 25. } else { 0. };
        let text_width = ui.painter().layout_no_wrap(title.clone(), font(size, true), ink()).size().x;
        let action_width = (text_width * 1.04 + 8.).min((r.width() - close_width - 12.).max(1.));
        let group = Rect::from_center_size(center, vec2(action_width + close_width, 54.));
        let action = Rect::from_min_size(group.min, vec2(action_width, group.height()));
        let res = ui.interact(action, ui.id().with("wave-main-action"), Sense::click());
        res.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name.as_str()));
        let zoom = ui.ctx().animate_bool_with_time(
            res.id.with("wave"),
            res.hovered(),
            if self.prefs.motion { 0.3 } else { 0. },
        );
        let scale = if res.is_pointer_button_down_on() {
            0.95
        } else {
            1. + 0.035 * zoom
        };
        let mut job = egui::text::LayoutJob::simple_singleline(title, font(size * scale, true), ink());
        job.wrap.max_width = (action.width() - 3.).max(1.);
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        let galley = ui.painter().layout_job(job);
        ui.painter().with_clip_rect(r.intersect(action)).galley(
            action.center() - galley.size() * 0.5,
            galley,
            ink(),
        );
        if has_theme {
            let close = Rect::from_center_size(
                pos2(action.right() + close_width * 0.5, action.center().y),
                vec2(22., 22.),
            );
            let close_response = ui.interact(close, ui.id().with("wave-remove-theme"), Sense::click());
            close_response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "Убрать тему"));
            if close_response.hovered() || close_response.has_focus() {
                ui.painter().circle_filled(close.center(), 11., surface_hover());
            }
            ui.painter().text(close.center(), Align2::CENTER_CENTER, X, font(14., false), ink_dim());
            if close_response.on_hover_text("Убрать тему").on_hover_cursor(CursorIcon::PointingHand).clicked() {
                self.open_station("user:onyourwave".into(), "Моя волна");
                return;
            }
        }
        if !home && r.width() >= 76. {
            self.wave_header_actions(ui, r, home);
        }
        if !home && self.player.wave.is_some() {
            if let Some(track) = self.current().cloned() {
                let area =
                    Rect::from_center_size(pos2(center.x, r.bottom() - 36.), vec2(221., 32.));
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(area)
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| {
                        self.cover(ui, track.cover_url.as_deref(), 32., false);
                        ui.allocate_ui_with_layout(
                            vec2(98., 32.),
                            Layout::top_down(Align::Min),
                            |ui| {
                                self.links(ui, &track, 12.5, 11.5);
                            },
                        );
                        let liked = self.liked.contains(&track.id);
                        if icon(
                            ui,
                            if liked { HEART_FILL } else { HEART },
                            "Мне нравится",
                            if liked { self.accent() } else { ink_dim() },
                        ) {
                            self.rate(track.id, false);
                        }
                        if icon(ui, SKIP_FORWARD_FILL, "Следующий трек", ink_dim()) {
                            self.next(false);
                        }
                    },
                );
            }
        }
        if !home && !self.loading {
            if let Some(pin) = self.catalog_pin_for_page() {
                res.context_menu(|ui| self.sidebar_pin_menu(ui, pin));
            }
        }
        if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            if self.page == Page::Wave {
                if self.player.wave.is_some() && self.player.station == self.view.station {
                    self.toggle()
                } else {
                    self.start(0)
                }
            } else {
                if self.player.wave.is_some() {
                    self.view.station = self.player.station.clone();
                    self.open(Page::Wave, "Моя волна");
                    if !self.playing() {
                        self.toggle();
                    }
                } else {
                    self.open_station("user:onyourwave".into(), "Моя волна");
                }
            }
        }
    }

    fn wave_header_actions(&mut self, ui: &mut Ui, panel: Rect, home: bool) {
        let header_y = panel.top() + if home { 4. } else { 12. };
        // Same centerline, opposite sides of the wave panel.
        if !home && !self.loading {
            let bounds = Rect::from_min_size(pos2(panel.left() + 8., header_y), Vec2::splat(33.));
            let mut pin = ui.new_child(UiBuilder::new()
                .id_salt("wave-hero-pin")
                .max_rect(bounds)
                .layout(Layout::left_to_right(Align::Center)));
            self.catalog_pin_button(&mut pin);
        }
        let busy = self.view.wheel.loading;
        let enabled = self.uid > 0 && !busy;
        let title = if busy { "Обновляем…" } else { "Встряхнуть" };
        let available = (panel.width() - if home { 16. } else { 57. }).max(1.);
        let width = 130f32.min(available);
        if width < 22. {
            return;
        }
        let height = 28.;
        let text = if width < 100. {
            SHUFFLE.to_owned()
        } else if busy {
            title.to_owned()
        } else {
            format!("{SHUFFLE}  {title}")
        };
        let bounds = Rect::from_min_size(
            pos2(panel.right() - width - 8., header_y + (33. - height) * 0.5),
            vec2(width, height),
        );
        if enabled && ui.is_rect_visible(bounds) {
            let shake = self.view.wheel.shake.clone();
            self.view.wheel.feedback(shake.as_ref(), false);
        }
        let mut button = ui.new_child(UiBuilder::new().id_salt("wave-shake").max_rect(bounds));
        let clicked = button
            .add_enabled_ui(enabled, |ui| {
                let response = btn(ui, &text, width, height, surface(), ink(), 13.);
                response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, title));
                response
                    .on_hover_text(self.view.wheel.notice.unwrap_or("Обновить миксы, не прерывая текущий трек"))
                    .on_disabled_hover_text(if busy { "Обновляем миксы" } else { "Войдите в аккаунт" })
                    .clicked()
            })
            .inner;
        if clicked {
            if self.prefs.motion {
                self.wave_fx.shake();
            }
            self.refresh_wheel();
            ui.ctx().request_repaint();
        }
    }
}

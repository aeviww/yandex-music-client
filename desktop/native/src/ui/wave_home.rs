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
                            Ok(_) => a.load(Page::Wave, "Моя волна"),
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
            "Моя волна"
        } else {
            self.station_name()
        };
        let center = r.center() - vec2(0., if home { 0. } else { 8. });
        let size = if home { 24. } else { 32. };
        let text_width = ui
            .painter()
            .layout_no_wrap(name.to_owned(), font(size, true), ink())
            .size()
            .x;
        let action = Rect::from_center_size(center, vec2((text_width + 54.).min(r.width()), 54.));
        let res = ui.interact(action, ui.id().with("wave-main-action"), Sense::click());
        res.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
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
        ui.painter().text(
            center,
            Align2::CENTER_CENTER,
            format!(
                "{} {}",
                if self.playing() && self.player.wave.is_some() {
                    if home {
                        WAVE_SINE
                    } else {
                        PAUSE_FILL
                    }
                } else {
                    PLAY_FILL
                },
                name
            ),
            font(size * scale, true),
            ink(),
        );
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
}

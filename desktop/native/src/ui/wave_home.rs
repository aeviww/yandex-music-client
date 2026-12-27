use super::*;

impl App {
    pub(super) fn wave_options(&mut self, ui: &mut Ui) {
        let accent = self.accent();
        let Some(info) = self.content.station.as_mut() else {
            return;
        };
        heading(ui, "Настроить волну");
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
            label(ui, title, 12., false, DIM);
            ui.add_space(3.);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6., 6.);
                for option in options {
                    let selected = choice.as_ref() == Some(&option.value);
                    let width = ui
                        .painter()
                        .layout_no_wrap(option.name.clone(), font(12., false), WHITE)
                        .size()
                        .x
                        + 16.;
                    let resp = btn(
                        ui,
                        &option.name,
                        width,
                        30.,
                        if selected {
                            blend(SURFACE, accent, 0.13)
                        } else {
                            SURFACE
                        },
                        if selected { accent } else { DIM },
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
            self.task(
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
        }
    }
    pub(super) fn wave(&mut self, ui: &mut Ui) {
        let home = self.page == Page::Home;
        let (r, _) = ui.allocate_exact_size(
            vec2(
                ui.available_width(),
                if home {
                    (ui.ctx().screen_rect().height() * 0.19).clamp(120., 184.)
                } else {
                    (ui.ctx().screen_rect().height() * 0.36).clamp(220., 370.)
                },
            ),
            Sense::hover(),
        );
        self.backdrop(ui, r);
        let name = if home {
            "Моя волна"
        } else {
            self.station_name()
        };
        let center = r.center() - vec2(0., if home { 0. } else { 8. });
        let size = if home { 24. } else { 32. };
        let text_width = ui
            .painter()
            .layout_no_wrap(name.to_owned(), font(size, true), WHITE)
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
                    PAUSE_FILL
                } else {
                    PLAY_FILL
                },
                name
            ),
            font(size * scale, true),
            WHITE,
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
                            if liked { self.accent() } else { DIM },
                        ) {
                            self.rate(track.id, false);
                        }
                        if icon(ui, SKIP_FORWARD_FILL, "Следующий трек", DIM) {
                            self.next(false);
                        }
                    },
                );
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
                self.open(Page::Wave, "Моя волна");
                self.auto_wave = true
            }
        }
    }
}

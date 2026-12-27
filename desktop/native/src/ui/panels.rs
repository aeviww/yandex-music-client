use super::*;
pub(super) fn mini_button(ui: &mut Ui) -> bool {
    icon(ui, PICTURE_IN_PICTURE, "Мини-плеер", ink_dim())
}

impl App {
    pub(super) fn fullscreen(&mut self) {
        if self.current().is_none() {
            return;
        }
        self.view.drawer = false;
        if self.page != Page::Lyrics {
            self.open(Page::Lyrics, "Текст песни");
        }
        self.view.fullscreen = !self.view.fullscreen;
        self.ctx
            .send_viewport_cmd(ViewportCommand::Fullscreen(self.view.fullscreen));
    }
    pub(super) fn route_text(&mut self, t: &TrackDto, title: bool) -> bool {
        if t.id.starts_with("local:") || t.id.starts_with("neuro:") || t.id.is_empty() {
            return false;
        }
        if title {
            let Some(id) = t.album_id.as_ref().filter(|id| !id.is_empty()) else {
                return false;
            };
            let page = Page::Album(id.clone());
            if self.page != page {
                self.open(page, t.album_title.as_deref().unwrap_or("Релиз"));
                self.content.cover = t.cover_url_large.clone().or(t.cover_url.clone());
            }
        } else if let Some(ar) = t.artists.first() {
            self.open(Page::Artist(ar.id.clone()), &ar.name)
        } else {
            return false;
        }
        self.view.drawer = false;
        true
    }
    pub(super) fn links(&mut self, ui: &mut Ui, t: &TrackDto, title_size: f32, by_size: f32) {
        let link = |ui: &mut Ui, text: &str, size: f32, heavy: bool, c: Color32| {
            let r = ui
                .add(
                    Label::new(RichText::new(text).font(font(size, heavy)).color(c))
                        .truncate()
                        .sense(Sense::click()),
                )
                .on_hover_cursor(CursorIcon::PointingHand);
            if r.hovered() {
                ui.painter()
                    .line_segment([r.rect.left_bottom(), r.rect.right_bottom()], (1., c));
            }
            r.clicked()
        };
        if link(ui, &t.title, title_size, true, ink()) {
            self.route_text(t, true);
        }
        let centered = ui.layout().horizontal_align() == Align::Center;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.;
            if centered {
                let measure = |text: &str| {
                    ui.painter()
                        .layout_no_wrap(text.to_owned(), font(by_size, false), ink_dim())
                        .size()
                        .x
                };
                let width = t.artists.iter().map(|ar| measure(&ar.name)).sum::<f32>()
                    + measure(", ") * t.artists.len().saturating_sub(1) as f32;
                ui.add_space(((ui.available_width() - width) * 0.5).max(0.));
            }
            for (i, ar) in t.artists.iter().enumerate() {
                if ui.available_width() < 14. {
                    break;
                }
                if i > 0 {
                    label(ui, ", ", by_size, false, ink_dim());
                }
                if link(ui, &ar.name, by_size, false, ink_dim()) && !ar.id.is_empty() {
                    self.open(Page::Artist(ar.id.clone()), &ar.name);
                    self.view.drawer = false;
                }
            }
        });
    }
    pub(super) fn quality_menu(&mut self, ui: &mut Ui) {
        let tip = match self.prefs.quality.as_str() {
            "lossless" => "Максимальное",
            "low" => "Экономное",
            "normal" => "Стандартное",
            _ => "Высокое",
        };
        let (rect, response) = ui.allocate_exact_size(vec2(30., 30.), Sense::click());
        let c = if response.hovered() { ink() } else { ink_dim() };
        let center = rect.center();
        for (x, width) in [(-7., 1.5), (-3.5, 1.), (0., 2.4), (4., 1.), (7., 1.5)] {
            ui.painter().rect_filled(
                Rect::from_center_size(center + vec2(x, 0.), vec2(width, 14.)),
                0.5,
                c,
            );
        }
        let response = response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(if self.player.stream_label.is_empty() {
                format!("Качество · {tip}")
            } else {
                format!("Качество · {tip}\n{}", self.player.stream_label)
            });
        let id = response.id.with("quality");
        if response.clicked() {
            ui.memory_mut(|m| m.toggle_popup(id));
        }
        egui::popup::popup_above_or_below_widget(
            ui,
            id,
            &response,
            egui::AboveOrBelow::Above,
            egui::PopupCloseBehavior::CloseOnClick,
            |ui| {
                ui.set_min_width(172.);
                for (key, title) in [
                    ("low", "Экономное"),
                    ("normal", "Стандартное"),
                    ("high", "Высокое"),
                    ("lossless", "Максимальное"),
                ] {
                    let selected = key == self.prefs.quality;
                    let r = btn(
                        ui,
                        "",
                        172.,
                        34.,
                        if selected {
                            surface_hover()
                        } else {
                            Color32::TRANSPARENT
                        },
                        ink(),
                        13.,
                    );
                    ui.painter().text(
                        r.rect.left_center() + vec2(10., 0.),
                        Align2::LEFT_CENTER,
                        title,
                        font(13., false),
                        ink(),
                    );
                    if selected {
                        ui.painter().text(
                            r.rect.right_center() - vec2(10., 0.),
                            Align2::RIGHT_CENTER,
                            CHECK,
                            font(15., false),
                            self.accent(),
                        );
                    }
                    if r.clicked() {
                        self.change_quality(key);
                        ui.memory_mut(|m| m.close_popup());
                    }
                }
            },
        );
    }
    pub(crate) fn rate_current(&mut self, dislike: bool) {
        if let Some(t) = self
            .current()
            .filter(|t| t.id.bytes().all(|v| v.is_ascii_digit()) && !t.id.is_empty())
        {
            self.rate(t.id.clone(), dislike);
        }
    }
    pub(super) fn shortcuts(&mut self, ctx: &Context) {
        let pressed = |mods, key| ctx.input_mut(|i| i.consume_key(mods, key));
        if pressed(Modifiers::NONE, Key::F) {
            self.rate_current(false)
        }
        if pressed(Modifiers::NONE, Key::D) {
            self.rate_current(true)
        }
        if pressed(Modifiers::NONE, Key::R) {
            self.player.repeat = (self.player.repeat + 1) % 3
        }
        if pressed(Modifiers::NONE, Key::S) {
            self.player.shuffle ^= true
        }
        for (arrow, letter, delta) in [
            (Key::ArrowRight, Key::L, 5000),
            (Key::ArrowLeft, Key::J, -5000),
        ] {
            if pressed(Modifiers::NONE, arrow) || pressed(Modifiers::NONE, letter) {
                if self.player.sink.is_some() {
                    let ms = (self.pos() + delta).clamp(
                        0,
                        self.current()
                            .and_then(|t| t.duration_ms)
                            .unwrap_or(i64::MAX)
                            .max(0),
                    );
                    self.seek_to(ms);
                }
            }
        }
        if pressed(Modifiers::NONE, Key::K) || pressed(Modifiers::NONE, Key::Space) {
            self.toggle()
        }
        if pressed(Modifiers::NONE, Key::N) || pressed(Modifiers::CTRL, Key::ArrowRight) {
            self.next(false)
        }
        if pressed(Modifiers::NONE, Key::P) || pressed(Modifiers::CTRL, Key::ArrowLeft) {
            self.play(self.player.index.saturating_sub(1))
        }
        for (key, d) in [(Key::ArrowUp, 0.05), (Key::ArrowDown, -0.05)] {
            if pressed(Modifiers::NONE, key) || pressed(Modifiers::CTRL, key) {
                self.prefs.volume = (self.prefs.volume + d).clamp(0., 1.);
                self.player.muted = false;
                self.volume();
            }
        }
        if pressed(Modifiers::NONE, Key::M) {
            self.player.muted ^= true;
            self.volume();
        }
        if self.view.full_size.is_some() {
            return;
        }
        if pressed(Modifiers::NONE, Key::F11) {
            self.fullscreen();
        }
        if (pressed(Modifiers::NONE, Key::W) || pressed(Modifiers::CTRL, Key::L))
            && self.current().is_some()
        {
            if self.page == Page::Lyrics {
                self.close_settings()
            } else {
                self.open(Page::Lyrics, "Текст песни")
            }
        }
        if self.uid != 0 && (pressed(Modifiers::NONE, Key::Q) || pressed(Modifiers::CTRL, Key::Q)) {
            if matches!(self.page, Page::Lyrics | Page::Settings) {
                self.close_settings()
            }
            self.view.drawer ^= true;
        }
    }
    pub(super) fn overlays(&mut self, ctx: &Context) {
        if self.view.drawer {
            SidePanel::right("queue-drawer")
                .exact_width((ctx.screen_rect().width() * 0.29).clamp(260., 390.))
                .resizable(false)
                .frame(panel().inner_margin(14))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        label(ui, "Очередь", 19., true, ink());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon(ui, X, "Закрыть", ink_dim()) {
                                self.view.drawer = false;
                            }
                        });
                    });
                    line(ui);
                    if self.player.queue.is_empty() {
                        label(ui, "Очередь пуста", 13., false, ink_dim());
                    }
                    ScrollArea::vertical().id_salt("queue-list").show_rows(
                        ui,
                        46.,
                        self.player.queue.len(),
                        |ui, range| {
                            for i in range {
                                let t = self.player.queue[i].clone();
                                ui.horizontal(|ui| {
                                    if self.cover(ui, t.cover_url.as_deref(), 38., false).clicked()
                                    {
                                        self.play(i);
                                    }
                                    ui.allocate_ui_with_layout(
                                        vec2((ui.available_width() - 40.).max(1.), 38.),
                                        Layout::top_down(Align::Min),
                                        |ui| {
                                            ui.set_min_width(ui.available_width());
                                            self.links(ui, &t, 13., 12.)
                                        },
                                    );
                                    let on = i == self.player.index;
                                    if icon(
                                        ui,
                                        if on && self.playing() {
                                            PAUSE_FILL
                                        } else {
                                            PLAY_FILL
                                        },
                                        "Воспроизведение",
                                        if on { self.accent() } else { ink_dim() },
                                    ) {
                                        if on {
                                            self.toggle()
                                        } else {
                                            self.play(i)
                                        }
                                    }
                                });
                            }
                        },
                    );
                });
        }
        if self.view.create {
            let response = Modal::new(Id::new("new-playlist"))
                .frame(
                    egui::Frame::new()
                        .fill(Color32::from_rgb(25, 25, 28))
                        .corner_radius(16.)
                        .inner_margin(24),
                )
                .show(ctx, |ui| {
                    ui.set_width(364.);
                    let saving = self.view.queue_playlist_tracks.is_some();
                    ui.horizontal(|ui| {
                        label(
                            ui,
                            if saving {
                                "Сохранить очередь"
                            } else {
                                "Новый плейлист"
                            },
                            21.,
                            true,
                            ink(),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon(ui, X, "Закрыть", ink_dim()) {
                                self.view.create = false;
                            }
                        });
                    });
                    ui.add_space(14.);
                    let r = field(ui, &mut self.new_list, "Название плейлиста", 364., false);
                    if self.new_list.is_empty() && !ui.ctx().wants_keyboard_input() {
                        r.request_focus();
                    }
                    ui.add_space(10.);
                    if let Some(tracks) = &self.view.queue_playlist_tracks {
                        label(
                            ui,
                            format!("Треков в приватном плейлисте: {}", tracks.len()),
                            13.,
                            false,
                            ink_dim(),
                        );
                        if !self.error.is_empty() {
                            ui.add(
                                Label::new(RichText::new(&self.error).color(Color32::LIGHT_RED))
                                    .wrap(),
                            );
                        }
                    } else {
                        ui.horizontal(|ui| {
                            label(ui, "Публичный плейлист", 13., false, ink());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let a = self.accent();
                                settings::switch(ui, &mut self.view.public, a)
                            });
                        });
                    }
                    ui.add_space(20.);
                    let valid = !self.new_list.trim().is_empty() && !self.view.creating;
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let submit = btn(
                            ui,
                            if self.view.creating {
                                "Создаём…"
                            } else if saving {
                                "Сохранить"
                            } else {
                                "Создать"
                            },
                            108.,
                            36.,
                            if valid {
                                self.accent()
                            } else {
                                surface_hover()
                            },
                            if valid { Color32::BLACK } else { ink_dim() },
                            13.,
                        )
                        .clicked()
                            || r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                        if valid && submit {
                            let title = self.new_list.trim().to_owned();
                            if let Some(tracks) = self.view.queue_playlist_tracks.clone() {
                                self.create_queue_playlist(title, tracks);
                                return;
                            }
                            let api = self.api.clone();
                            let uid = self.uid;
                            let public = self.view.public;
                            self.view.creating = true;
                            self.task(
                                async move { api.playlist_create(uid, &title, public).await },
                                move |a, r| {
                                    a.view.creating = false;
                                    if a.uid == uid {
                                        match r {
                                            Ok(list) => {
                                                let kind = list.kind;
                                                a.playlists.insert(0, list);
                                                a.view
                                                    .catalog_cache
                                                    .save_playlist_index(&a.playlists);
                                                a.view
                                                    .catalog_cache
                                                    .save_playlist((uid, kind), &[]);
                                                a.view.create = false;
                                            }
                                            Err(e) => {
                                                a.error = e;
                                                a.view.create = false;
                                            }
                                        }
                                    }
                                },
                            );
                        }
                        if pill(ui, "Отмена", false) {
                            self.view.create = false;
                        }
                    });
                });
            if response.should_close() {
                self.view.create = false;
            }
            if !self.view.create {
                self.view.queue_playlist_tracks = None;
            }
        }
    }
    pub(super) fn neuro_cards(&mut self, ui: &mut Ui) {
        if self.content.neuro.is_empty() {
            return;
        }
        ui.add_space(24.);
        label(ui, "Нейромузыка", 18., true, ink());
        ui.add_space(12.);
        let width = ui.available_width();
        let card_width = if width < 470. {
            (width * 0.78).max(1.)
        } else {
            ((width - 36.) / 3.).max(1.)
        };
        ScrollArea::horizontal()
            .id_salt("neuro")
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 18.;
                    for i in 0..self.content.neuro.len() {
                        let n = &self.content.neuro[i];
                        let t = TrackDto {
                            id: format!("neuro:{}", n.id),
                            title: n.title.clone(),
                            cover_url: n.cover_url.clone(),
                            available: true,
                            ..Default::default()
                        };
                        let on = self.current().is_some_and(|v| v.id == t.id);
                        let bg = super::shelves::home_color(n.color.as_deref())
                            .unwrap_or(surface_hover());
                        let fg = ink();
                        let (rect, r) =
                            ui.allocate_exact_size(vec2(card_width, 60.), Sense::click());
                        if ui.is_rect_visible(rect) {
                            let hover = ui.ctx().animate_bool_with_time(
                                r.id.with("neuro"),
                                r.hovered(),
                                ui.style().animation_time,
                            );
                            let down = ui.ctx().animate_bool_with_time(
                                r.id.with("press"),
                                r.is_pointer_button_down_on(),
                                ui.style().animation_time,
                            );
                            ui.painter().rect_filled(
                                rect.shrink(down * 1.2),
                                10.,
                                blend(bg, ink(), hover * 0.1),
                            );
                            let painter = ui
                                .painter()
                                .with_clip_rect(rect.shrink(12.).intersect(ui.clip_rect()));
                            let mut job = egui::text::LayoutJob::simple(
                                t.title.clone(),
                                font(17., true),
                                fg,
                                (card_width - 62.).max(10.),
                            );
                            job.wrap.max_rows = 1;
                            job.wrap.break_anywhere = true;
                            let text = painter.layout_job(job);
                            let glyph = if on && self.playing() {
                                PAUSE_FILL
                            } else {
                                PLAY_FILL
                            };
                            let start = rect.center().x - (text.size().x + 26.) / 2.;
                            painter.text(
                                pos2(start + 8., rect.center().y),
                                Align2::CENTER_CENTER,
                                glyph,
                                font(16., false),
                                fg,
                            );
                            painter.galley(
                                pos2(start + 26., rect.center().y - text.size().y / 2.),
                                text,
                                fg,
                            );
                        }
                        if r.on_hover_cursor(CursorIcon::PointingHand)
                            .on_hover_text(&t.title)
                            .clicked()
                        {
                            if on {
                                self.toggle();
                            } else {
                                self.player.wave = None;
                                self.player.queue = vec![t];
                                self.play(0);
                            }
                        }
                    }
                });
            });
    }
}

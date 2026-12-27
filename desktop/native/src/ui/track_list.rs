use super::*;

impl App {
    pub(super) fn rows(&mut self, ui: &mut Ui) {
        self.rows_limited(ui, usize::MAX);
    }

    pub(super) fn rows_limited(&mut self, ui: &mut Ui, limit: usize) {
        let q = self.filter.trim().to_lowercase();
        let ids: Vec<_> = self
            .content
            .tracks
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                q.is_empty()
                    || format!(
                        "{} {} {}",
                        t.title,
                        artist(t),
                        t.album_title.as_deref().unwrap_or("")
                    )
                    .to_lowercase()
                    .contains(&q)
            })
            .map(|(i, _)| i)
            .take(limit)
            .collect();
        if ids.is_empty() {
            if !self.loading && self.error.is_empty() {
                label(
                    ui,
                    match self.page {
                        Page::Queue => "Очередь пуста",
                        Page::Pinned if self.view.track_pins.loading => "Загрузка закреплений…",
                        Page::Pinned
                            if self.prefs.sync_pins && self.view.track_pins.error.is_some() =>
                        {
                            "Обнови список, чтобы повторить запрос."
                        }
                        Page::Pinned if q.is_empty() => "Закрепи трек через его контекстное меню.",
                        Page::Local => "Выбери папку с музыкой",
                        Page::Search if self.query.is_empty() => "Введи запрос для поиска",
                        _ => "Нет треков",
                    },
                    14.,
                    false,
                    DIM,
                )
            }
            return;
        }
        let w = ui.available_width();
        if self.page != Page::Search {
            let (r, _) = ui.allocate_exact_size(vec2(w, 20.), Sense::hover());
            for (x, caption) in [
                (9., "#"),
                (88., "Н А З В А Н И Е"),
                (w * 0.57, "А Л Ь Б О М"),
                (w - 52., "В Р Е М Я"),
            ] {
                ui.painter().text(
                    r.left_center() + vec2(x, 0.),
                    Align2::LEFT_CENTER,
                    caption,
                    font(10., true),
                    DIM,
                );
            }
            line(ui);
        }
        let step = 49. + ui.spacing().item_spacing.y;
        let top = ui.next_widget_position().y;
        let start = (((ui.clip_rect().top() - top) / step).floor() as usize).min(ids.len());
        let end = (((ui.clip_rect().bottom() - top) / step).ceil() as usize)
            .min(ids.len())
            .max(start);
        if start > 0 {
            ui.add_space(step * start as f32)
        }
        for k in start..end {
            let i = ids[k];
            let t = self.content.tracks[i].clone();
            let active = if self.page == Page::Queue {
                self.player.index == i
            } else {
                self.current().is_some_and(|p| p.id == t.id)
            };
            let (r, res) = ui.allocate_exact_size(vec2(w, 49.), Sense::click());
            let y = r.center().y;
            let x = r.left();
            let hover = res.hovered();
            let a = self.accent();
            let opacity = ui.ctx().animate_bool_with_time(
                ui.id().with(("track", i)),
                hover || active,
                ui.style().animation_time,
            );
            if opacity > 0. {
                ui.painter().rect_filled(
                    r,
                    8.,
                    (if hover { ACTIVE } else { SURFACE }).gamma_multiply(opacity),
                );
            }
            let txt =
                |dx: f32, dy: f32, width: f32, s: &str, size: f32, heavy: bool, c: Color32| {
                    let mut job = egui::text::LayoutJob::simple_singleline(
                        s.to_owned(),
                        font(size, heavy),
                        c,
                    );
                    job.wrap.max_width = width.max(1.);
                    job.wrap.max_rows = 1;
                    job.wrap.break_anywhere = true;
                    let galley = ui.painter().layout_job(job);
                    ui.painter()
                        .galley(pos2(x + dx, y + dy - galley.size().y / 2.), galley, c);
                };
            let number = (k + 1).to_string();
            txt(
                9.,
                0.,
                32.,
                if active && self.playing() {
                    PAUSE_FILL
                } else if hover {
                    PLAY_FILL
                } else {
                    &number
                },
                12.,
                false,
                if active { a } else { DIM },
            );
            txt(
                88.,
                -9.,
                w * 0.57 - 96.,
                &t.title,
                13.,
                true,
                if active { a } else { WHITE },
            );
            txt(88., 9., w * 0.57 - 96., &artist(&t), 12., false, DIM);
            txt(
                w * 0.57,
                0.,
                w * 0.43 - 90.,
                t.album_title.as_deref().unwrap_or(""),
                12.,
                false,
                DIM,
            );
            txt(
                w - 52.,
                0.,
                52.,
                &clock(t.duration_ms.unwrap_or(0)),
                12.,
                false,
                DIM,
            );
            if self.liked.contains(&t.id) {
                txt(w - 84., 0., 22., HEART_FILL, 15., false, a)
            }
            let art = Rect::from_center_size(pos2(x + 59., y), Vec2::splat(36.));
            if let Some(id) = t.cover_url.as_deref().and_then(|url| self.art(url)) {
                Image::new((id, art.size()))
                    .corner_radius(7.)
                    .paint_at(ui, art)
            } else {
                ui.painter().rect_filled(art, 7., LINE);
                txt(51., 0., 24., MUSIC_NOTES_SIMPLE, 16., false, DIM)
            }
            if res.clicked() {
                if let Some(pt) = res.interact_pointer_pos() {
                    if pt.x >= x + 88. && pt.x < x + w * 0.57 && self.route_text(&t, pt.y < y) {
                        return;
                    }
                }
                if active {
                    self.toggle()
                } else {
                    self.start(i)
                }
            }
            let mut route = None;
            res.on_hover_cursor(CursorIcon::PointingHand)
                .context_menu(|ui| {
                    if ui.button("Добавить в очередь").clicked() {
                        self.player.queue.push(t.clone());
                        if self.page == Page::Queue {
                            self.content.tracks.push(t.clone())
                        }
                        ui.close_menu()
                    }
                    if !t.id.starts_with("local:") {
                        if self.uid != 0 {
                            let pins = &self.view.track_pins;
                            let text = if pins.tracks.iter().any(|pin| pin.id == t.id) {
                                "Открепить трек"
                            } else {
                                "Закрепить трек"
                            };
                            if ui
                                .add_enabled(
                                    pins.ready && !pins.loading && !t.id.is_empty(),
                                    Button::new(text),
                                )
                                .clicked()
                            {
                                self.toggle_track_pin(t.clone());
                                ui.close_menu();
                            }
                            if let Some(error) = &self.view.track_pins.error {
                                ui.add(
                                    Label::new(RichText::new(error).color(Color32::LIGHT_RED))
                                        .wrap(),
                                );
                            }
                        }
                        self.censor_menu(ui, &t);
                        if ui
                            .button(if self.liked.contains(&t.id) {
                                "Убрать из любимых"
                            } else {
                                "Мне нравится"
                            })
                            .clicked()
                        {
                            self.rate(t.id.clone(), false);
                            ui.close_menu()
                        }
                        if let Some(ar) = t.artists.first() {
                            if ui.button(&ar.name).clicked() {
                                route = Some((Page::Artist(ar.id.clone()), ar.name.clone()))
                            }
                        }
                        if let Some(id) = &t.album_id {
                            ui.menu_button("Добавить в плейлист", |ui| {
                                let uid = self.uid;
                                for p in self
                                    .playlists
                                    .iter()
                                    .filter(|p| p.owner_uid.unwrap_or(uid) == uid)
                                {
                                    if ui.button(&p.title).clicked() {
                                        let api = self.api.clone();
                                        let track = t.id.clone();
                                        let album = id.clone();
                                        let kind = p.kind;
                                        self.task(
                                            async move {
                                                api.playlist_insert(uid, kind, 0, &track, &album)
                                                    .await
                                            },
                                            move |a, r| {
                                                if a.uid == uid {
                                                    match r {
                                                        Ok(_) => {
                                                            if let Some(p) = a
                                                                .playlists
                                                                .iter_mut()
                                                                .find(|p| p.kind == kind)
                                                            {
                                                                p.track_count += 1;
                                                            }
                                                        }
                                                        Err(e) => a.error = e,
                                                    }
                                                }
                                            },
                                        );
                                        ui.close_menu();
                                    }
                                }
                            });
                            if ui.button("Перейти к альбому").clicked() {
                                route = Some((
                                    Page::Album(id.clone()),
                                    t.album_title.clone().unwrap_or_default(),
                                ))
                            }
                        }
                        if ui.button("Похожие треки").clicked() {
                            route = Some((Page::Similar(t.id.clone()), "Похожие треки".into()))
                        }
                        if route.is_some() {
                            ui.close_menu()
                        }
                    }
                });
            if let Some((p, title)) = route {
                self.open(p, &title);
                return;
            }
        }
        if end < ids.len() {
            ui.add_space(step * (ids.len() - end) as f32)
        }
    }
    pub(super) fn censor_menu(&mut self, ui: &mut Ui, t: &TrackDto) {
        if self.prefs.censor && media::censor_available(&t.id) {
            let key = t.id.split(':').next().unwrap_or(&t.id);
            let original = self.prefs.censor_original.contains(key);
            if ui
                .selectable_label(original, "Версия Яндекс Музыки")
                .clicked()
            {
                self.set_censor_original(&t.id, true);
                ui.close_menu();
            }
            if ui
                .selectable_label(!original, "Без цензуры · FckCensor")
                .clicked()
            {
                self.set_censor_original(&t.id, false);
                ui.close_menu();
            }
            ui.separator();
        }
    }
}

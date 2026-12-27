use super::*;

#[derive(Clone, Copy)]
enum PlaylistEdit {
    Insert,
    Remove(usize),
    Move(usize, usize),
}

pub(super) fn menu_item(ui: &mut Ui, glyph: &str, title: &str) -> bool {
    menu_row(ui, glyph, title, None)
}

fn menu_row(
    ui: &mut Ui,
    glyph: &str,
    title: &str,
    thumbnail: Option<(Option<TextureId>, bool)>,
) -> bool {
    let height = if thumbnail.is_some() { 32. } else { 27. };
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let highlighted = ui.is_enabled() && (response.hovered() || response.has_focus());
    if highlighted {
        ui.painter()
            .rect_filled(rect, CONTROL_RADIUS, surface_hover());
    }
    let painter = ui.painter().with_clip_rect(rect.shrink2(vec2(5., 0.)));
    let name_left = if let Some((texture, round)) = thumbnail {
        let photo = Rect::from_center_size(rect.left_center() + vec2(17., 0.), Vec2::splat(22.));
        let radius = if round { 11. } else { 4. };
        if let Some(texture) = texture {
            Image::new((texture, photo.size()))
                .corner_radius(radius)
                .paint_at(ui, photo);
        } else {
            painter.rect_filled(photo, radius, divider());
            painter.text(
                photo.center(),
                Align2::CENTER_CENTER,
                glyph,
                font(11., false),
                ink_dim(),
            );
        }
        35.
    } else {
        painter.text(
            rect.left_center() + vec2(16., 0.),
            Align2::CENTER_CENTER,
            glyph,
            font(15., false),
            if highlighted { ink() } else { ink_muted() },
        );
        32.
    };
    let mut text = egui::text::LayoutJob::simple_singleline(
        title.into(),
        font(12., false),
        if !ui.is_enabled() {
            ink_muted()
        } else if highlighted {
            ink()
        } else {
            ink_dim()
        },
    );
    text.wrap.max_width = (rect.width() - name_left - 8.).max(1.);
    text.wrap.max_rows = 1;
    text.wrap.break_anywhere = true;
    let galley = painter.layout_job(text);
    let truncated = galley.elided;
    painter.galley(
        rect.left_center() + vec2(name_left, -galley.size().y / 2.),
        galley,
        ink(),
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), title));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if truncated {
        response.on_hover_text(title).clicked()
    } else {
        response.clicked()
    }
}

fn style_track_menu(ui: &mut Ui) {
    ui.set_width(228.);
    ui.spacing_mut().item_spacing.y = 1.;
    ui.spacing_mut().button_padding = vec2(9., 5.);
    ui.spacing_mut().interact_size.y = 27.;
}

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
        self.rows_indexed(ui, &ids);
    }

    pub(super) fn rows_indexed(&mut self, ui: &mut Ui, ids: &[usize]) {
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
                        Page::Pinned if self.filter.trim().is_empty() => {
                            "Закрепи трек через его контекстное меню."
                        }
                        Page::Local => "Выбери папку с музыкой",
                        Page::Library => "Под эти условия ничего не нашлось",
                        Page::Search if self.query.is_empty() => "Введи запрос для поиска",
                        _ => "Нет треков",
                    },
                    14.,
                    false,
                    ink_dim(),
                )
            }
            return;
        }
        let playlist = match self.page {
            Page::Playlist(owner, kind) => Some((owner, kind)),
            _ => None,
        };
        let pins = playlist.and_then(|key| self.playlist_track_pins(key)).cloned().unwrap_or_default();
        let ordered = if pins.is_empty() {
            None
        } else {
            let mut ordered = ids.to_vec();
            ordered.sort_by_key(|&index| !pins.contains(&self.content.tracks[index].id));
            Some(ordered)
        };
        let ids = ordered.as_deref().unwrap_or(ids);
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
                    ink_dim(),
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
        let owner_playlist = match self.page {
            Page::Playlist(owner, kind) if owner == self.uid && kind > 0 => Some((owner, kind)),
            _ => None,
        };
        if owner_playlist.is_some()
            && self.filter.trim().is_empty()
            && egui::DragAndDrop::payload::<(u64, usize)>(ui.ctx()).is_some_and(|p| p.0 == self.rev)
        {
            if let Some(pointer) = ui.ctx().pointer_hover_pos() {
                let viewport = ui.clip_rect();
                if viewport.contains(pointer) {
                    let top = (32. - (pointer.y - viewport.top())).max(0.);
                    let bottom = (32. - (viewport.bottom() - pointer.y)).max(0.);
                    if top != bottom {
                        let time = ui.input(|input| input.stable_dt.min(0.05));
                        ui.scroll_with_delta_animation(
                            vec2(0., (top - bottom) * 12. * time),
                            egui::style::ScrollAnimation::none(),
                        );
                        ui.ctx().request_repaint();
                    }
                }
            }
        }
        let mut drop = None;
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
            let hover = res.contains_pointer();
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
                    (if hover { surface_hover() } else { surface() }).gamma_multiply(opacity),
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
            let pinned = pins.contains(&t.id);
            txt(
                9.,
                0.,
                32.,
                if active && self.playing() {
                    PAUSE_FILL
                } else if hover {
                    PLAY_FILL
                } else if pinned {
                    PUSH_PIN
                } else {
                    &number
                },
                12.,
                false,
                if active || pinned { a } else { ink_dim() },
            );
            txt(
                88.,
                -9.,
                w * 0.57 - 96.,
                &t.title,
                13.,
                true,
                if active { a } else { ink() },
            );
            txt(88., 9., w * 0.57 - 96., &artist(&t), 12., false, ink_dim());
            txt(
                w * 0.57,
                0.,
                w * 0.43 - 90.,
                t.album_title.as_deref().unwrap_or(""),
                12.,
                false,
                ink_dim(),
            );
            txt(
                w - 52.,
                0.,
                52.,
                &clock(t.duration_ms.unwrap_or(0)),
                12.,
                false,
                ink_dim(),
            );
            let liked = self.liked.contains(&t.id);
            let rateable = self.uid != 0
                && !t.id.is_empty()
                && !t.id.starts_with("local:")
                && !t.id.starts_with("neuro:");
            let mut action_used = false;
            let mut play_clicked = res.clicked();
            if rateable && (hover || liked) {
                let heart = Rect::from_center_size(pos2(r.right() - 82., y), vec2(27., 36.));
                let action = ui
                    .interact(heart, res.id.with("like"), Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(if liked {
                        "Убрать из «Мне нравится»"
                    } else {
                        "Нравится"
                    });
                ui.painter().text(
                    heart.center(),
                    Align2::CENTER_CENTER,
                    if liked { HEART_FILL } else { HEART },
                    font(15., false),
                    if liked { a } else { ink_dim() },
                );
                if action.clicked() {
                    self.rate(t.id.clone(), false);
                    action_used = true;
                }
            }
            if let Some(key) = owner_playlist.filter(|key| !self.view.playlist_edits.contains(key))
            {
                if self.filter.trim().is_empty() && !self.loading && !pinned {
                    let handle = Rect::from_min_max(r.min, pos2(r.left() + 34., r.bottom()));
                    let drag = ui
                        .interact(handle, res.id.with("reorder"), Sense::click_and_drag())
                        .on_hover_cursor(CursorIcon::Grab)
                        .on_hover_text("Щёлкни для воспроизведения или перетащи трек");
                    play_clicked |= drag.clicked();
                    drag.dnd_set_drag_payload((self.rev, i));
                    if drag.hovered() || drag.dragged() {
                        ui.painter()
                            .rect_filled(handle.shrink(2.), 5., surface_hover());
                        ui.painter().text(
                            handle.center(),
                            Align2::CENTER_CENTER,
                            DOTS_SIX_VERTICAL,
                            font(17., false),
                            ink_dim(),
                        );
                    }
                    if let Some(payload) = res.dnd_hover_payload::<(u64, usize)>() {
                        if payload.0 == self.rev && payload.1 != i {
                            let edge = if payload.1 < i { r.bottom() } else { r.top() };
                            ui.painter().hline(r.x_range(), edge, Stroke::new(2_f32, a));
                        }
                    }
                    if let Some(payload) = res.dnd_release_payload::<(u64, usize)>() {
                        if payload.0 == self.rev && payload.1 != i {
                            drop = Some((key, PlaylistEdit::Move(payload.1, i), t.clone()));
                        }
                    }
                }
            }
            let art = Rect::from_center_size(pos2(x + 59., y), Vec2::splat(36.));
            if let Some(id) = t.cover_url.as_deref().and_then(|url| self.art(url)) {
                Image::new((id, art.size()))
                    .corner_radius(7.)
                    .paint_at(ui, art)
            } else {
                ui.painter().rect_filled(art, 7., divider());
                txt(51., 0., 24., MUSIC_NOTES_SIMPLE, 16., false, ink_dim())
            }
            if play_clicked && !action_used {
                if let Some(pt) = res.interact_pointer_pos() {
                    if pt.x >= x + w * 0.57 && pt.x < x + w - 105. && self.route_text(&t, true) {
                        return;
                    }
                    if pt.x >= x + 88. && pt.x < x + w * 0.57 && self.route_text(&t, pt.y < y) {
                        return;
                    }
                }
                if active {
                    self.toggle()
                } else if self.page == Page::Library {
                    self.play_library_results(ids, k);
                } else {
                    self.start(i)
                }
            }
            if self.track_menu(
                res.on_hover_cursor(CursorIcon::PointingHand),
                &t,
                playlist.map(|key| (key, i)),
            ) {
                return;
            }
        }
        if let Some((key, edit, track)) = drop {
            self.edit_playlist(key, edit, track);
        }
        if end < ids.len() {
            ui.add_space(step * (ids.len() - end) as f32)
        }
    }
    pub(super) fn track_menu(
        &mut self,
        response: Response,
        t: &TrackDto,
        playlist_row: Option<((i64, i64), usize)>,
    ) -> bool {
        let mut menu_action = None;
        let mut edit = None;
        let liked = self.liked.contains(&t.id);
        let rateable = self.uid != 0
            && !t.id.is_empty()
            && !t.id.starts_with("local:")
            && !t.id.starts_with("neuro:");
        response.context_menu(|ui| {
            style_track_menu(ui);
            let section =
                |ui: &mut Ui, icon: &str, title: &str, content: &mut dyn FnMut(&mut Ui)| {
                    ui.menu_button(
                        RichText::new(format!("{icon}   {title}"))
                            .font(font(12., false))
                            .color(ink_dim()),
                        |ui| {
                            style_track_menu(ui);
                            content(ui);
                        },
                    );
                };

            if rateable
                && menu_item(
                    ui,
                    if liked { HEART_FILL } else { HEART },
                    if liked {
                        "Убрать из «Мне нравится»"
                    } else {
                        "Нравится"
                    },
                )
            {
                self.rate(t.id.clone(), false);
                ui.close_menu();
            }
            if rateable
                && menu_item(
                    ui,
                    THUMBS_DOWN,
                    if self.page == Page::Disliked {
                        "Убрать из «Не нравится»"
                    } else {
                        "Не нравится"
                    },
                )
            {
                self.rate(t.id.clone(), true);
                ui.close_menu();
            }
            if menu_item(ui, PLAY_CIRCLE, "Слушать следующим") {
                let next = (self.player.index + 1).min(self.player.queue.len());
                self.enqueue_track(t.clone(), next);
                ui.close_menu();
            }
            if menu_item(ui, LIST_PLUS, "Добавить в очередь") {
                self.enqueue_track(t.clone(), self.player.queue.len());
                ui.close_menu();
            }
            if !rateable {
                return;
            }

            if let Some((key, _)) = playlist_row {
                let pinned = self.playlist_track_pins(key).is_some_and(|pins| pins.contains(&t.id));
                if menu_item(ui, if pinned { PUSH_PIN_SLASH } else { PUSH_PIN },
                    if pinned { "Открепить в плейлисте" } else { "Закрепить в плейлисте" }) {
                    self.toggle_playlist_track_pin(key, &t.id);
                    ui.close_menu();
                }
            }
            let pins = &self.view.track_pins;
            if pins.ready && !pins.loading {
                let pinned = pins.tracks.iter().any(|pin| pin.id == t.id);
                if menu_item(ui, if pinned { PUSH_PIN_SLASH } else { PUSH_PIN },
                    if pinned { "Открепить в сайдбаре" } else { "Закрепить в сайдбаре" }) {
                    self.toggle_track_pin(t.clone());
                    ui.close_menu();
                }
            }

            ui.separator();
            let editable = playlist_row.filter(|((owner, kind), _)| *owner == self.uid && *kind > 0);
            if t.album_id.is_some() || editable.is_some() {
                section(ui, PLAYLIST, "Плейлисты", &mut |ui| {
                    if let Some((key, index)) = editable {
                        let pending = self.view.playlist_edits.contains(&key) || self.loading;
                        ui.add_enabled_ui(!pending, |ui| {
                            let last = self.content.tracks.len().saturating_sub(1);
                            section(
                                ui,
                                ARROWS_DOWN_UP,
                                "Переместить трек",
                                &mut |ui| {
                                    for (target, title) in [
                                        (0, "В начало"),
                                        (index.saturating_sub(1), "На позицию выше"),
                                        ((index + 1).min(last), "На позицию ниже"),
                                        (last, "В конец"),
                                    ] {
                                        ui.add_enabled_ui(target != index, |ui| {
                                            if menu_item(ui, ARROWS_DOWN_UP, title) {
                                                edit =
                                                    Some((key, PlaylistEdit::Move(index, target)));
                                                ui.close_menu();
                                            }
                                        });
                                    }
                                },
                            );
                            if menu_item(ui, TRASH, "Удалить из плейлиста") {
                                edit = Some((key, PlaylistEdit::Remove(index)));
                                ui.close_menu();
                            }
                        });
                        ui.separator();
                    }
                    if t.album_id.is_some() {
                        self.playlist_targets(ui, t);
                    }
                });
            }
            if let Some(id) = &t.album_id {
                if menu_item(ui, VINYL_RECORD, "Открыть релиз") {
                    menu_action = Some((
                        Page::Album(id.clone()),
                        String::new(),
                        t.album_title.clone().unwrap_or_else(|| "Релиз".into()),
                    ));
                    ui.close_menu();
                }
            }
            let artists: Vec<_> = t
                .artists
                .iter()
                .filter(|artist| !artist.id.is_empty())
                .collect();
            if let [ar] = artists.as_slice() {
                if self.menu_artist(ui, ar, &format!("К артисту · {}", ar.name)) {
                    menu_action =
                        Some((Page::Artist(ar.id.clone()), String::new(), ar.name.clone()));
                    ui.close_menu();
                }
            } else if !artists.is_empty() {
                section(ui, USERS_THREE, "Исполнители", &mut |ui| {
                    for artist in &artists {
                        if self.menu_artist(ui, artist, &artist.name) {
                            menu_action = Some((
                                Page::Artist(artist.id.clone()),
                                String::new(),
                                artist.name.clone(),
                            ));
                            ui.close_menu();
                        }
                    }
                });
            }
            section(ui, WAVE_SINE, "Волна и похожие", &mut |ui| {
                if menu_item(ui, WAVE_SINE, "Моя волна по треку") {
                    menu_action = Some((Page::Wave, format!("track:{}", t.id), t.title.clone()));
                    ui.close_menu();
                }
                if let Some(artist) = artists.first() {
                    if menu_item(ui, WAVE_SINE, "Волна по артисту") {
                        menu_action = Some((
                            Page::Wave,
                            format!("artist:{}", artist.id),
                            artist.name.clone(),
                        ));
                        ui.close_menu();
                    }
                }
                if menu_item(ui, SPARKLE, "Похожие треки") {
                    menu_action = Some((
                        Page::Similar(t.id.clone()),
                        String::new(),
                        "Похожие треки".into(),
                    ));
                    ui.close_menu();
                }
            });
            section(ui, DOTS_THREE, "Ещё", &mut |ui| {
                if menu_item(ui, LINK_SIMPLE, "Скопировать ссылку") {
                    let id = crate::yandex::urlencode(&t.id);
                    let link = t.album_id.as_deref().map_or_else(
                        || format!("https://music.yandex.ru/track/{id}"),
                        |album| {
                            format!(
                                "https://music.yandex.ru/album/{}/track/{id}",
                                crate::yandex::urlencode(album)
                            )
                        },
                    );
                    ui.ctx().copy_text(link);
                    ui.close_menu();
                }
                if let Some(cover) = t.cover_url_large.as_ref().or(t.cover_url.as_ref()) {
                    if menu_item(ui, ARROWS_OUT_SIMPLE, "Открыть обложку") {
                        self.open_artwork(&t.title, [cover.clone()]);
                        ui.close_menu();
                    }
                }
                self.censor_menu(ui, t);
            });
        });
        if let Some((key, action)) = edit {
            self.edit_playlist(key, action, t.clone());
        }
        let Some((page, station, title)) = menu_action else {
            return false;
        };
        if page == Page::Wave {
            self.open_station(station, &format!("Волна: {title}"));
        } else if self.page != page {
            self.open(page, &title);
        }
        true
    }

    fn menu_artist(&mut self, ui: &mut Ui, artist: &ArtistDto, title: &str) -> bool {
        let cover = artist.cover_url.clone().or_else(|| {
            if let Some(known) = self.view.artist_menu_art.get(&artist.id) {
                return known.clone();
            }
            if self.view.artist_menu_art.len() >= 256 {
                self.view.artist_menu_art.clear();
            }
            let id = artist.id.clone();
            self.view.artist_menu_art.insert(id.clone(), None);
            let api = self.api.clone();
            self.task(
                async move { api.artist_cover(&id).await.map(|cover| (id, cover)) },
                |app, result| {
                    if let Ok((id, cover)) = result {
                        app.view.artist_menu_art.insert(id, cover);
                    }
                },
            );
            None
        });
        let photo = cover.as_deref().and_then(|url| self.art(url));
        let initial: String = artist
            .name
            .chars()
            .next()
            .into_iter()
            .flat_map(char::to_uppercase)
            .collect();
        menu_row(ui, &initial, title, Some((photo, true)))
    }

    fn playlist_targets(&mut self, ui: &mut Ui, track: &TrackDto) {
        let uid = self.uid;
        let lists: Vec<_> = self
            .playlists
            .iter()
            .filter(|p| p.owner_uid.unwrap_or(uid) == uid && p.kind > 0)
            .map(|p| (p.kind, p.title.clone(), p.cover_url.clone()))
            .collect();
        if lists.is_empty() {
            label(ui, "Нет своих плейлистов", 12., false, ink_dim());
            return;
        }
        let count = 6;
        let pages = lists.len().div_ceil(count);
        let id = ui.id().with(("playlist-target-page", &track.id));
        let mut page = ui
            .data_mut(|data| data.get_temp::<usize>(id).unwrap_or(0))
            .min(pages - 1);
        ui.horizontal(|ui| {
            label(ui, "Добавить в плейлист", 12., true, ink());
            if pages > 1 {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add_enabled(page + 1 < pages, Button::new(CARET_RIGHT).frame(false))
                        .clicked()
                    {
                        page += 1;
                    }
                    if ui
                        .add_enabled(page > 0, Button::new(CARET_LEFT).frame(false))
                        .clicked()
                    {
                        page -= 1;
                    }
                    label(ui, format!("{} / {pages}", page + 1), 11., false, ink_dim());
                });
            }
        });
        ui.data_mut(|data| data.insert_temp(id, page));
        for (kind, title, cover) in lists.iter().skip(page * count).take(count) {
            let key = (uid, *kind);
            ui.add_enabled_ui(!self.view.playlist_edits.contains(&key), |ui| {
                let photo = cover.as_deref().and_then(|url| self.art(url));
                if menu_row(ui, PLAYLIST, title, Some((photo, false))) {
                    self.edit_playlist(key, PlaylistEdit::Insert, track.clone());
                    ui.close_menu();
                }
            });
        }
    }

    fn enqueue_track(&mut self, track: TrackDto, at: usize) {
        self.player.queue.insert(at, track.clone());
        if self.page == Page::Queue {
            self.content.tracks.insert(at, track);
        }
    }

    fn edit_playlist(&mut self, key: (i64, i64), edit: PlaylistEdit, track: TrackDto) {
        if key.0 != self.uid || !self.view.playlist_edits.insert(key) {
            return;
        }
        let (owner, kind) = key;
        let auth = self.auth_rev;
        let api = self.api.clone();
        let expected = match edit {
            PlaylistEdit::Move(..) => self.content.tracks.iter().map(|t| t.id.clone()).collect(),
            _ => Vec::new(),
        };
        let album = track.album_id.unwrap_or_else(|| track.id.clone());
        self.task(
            async move {
                match edit {
                    PlaylistEdit::Insert => {
                        api.playlist_insert(owner, kind, 0, &track.id, &album).await
                    }
                    PlaylistEdit::Remove(index) => {
                        api.playlist_delete(owner, kind, index as i64, &track.id, &album)
                            .await
                    }
                    PlaylistEdit::Move(from, to) => {
                        api.playlist_move(owner, kind, from, to, &expected).await
                    }
                }?;
                api.playlist_tracks(owner, kind).await
            },
            move |app, result| {
                if app.auth_rev != auth {
                    return;
                }
                app.view.playlist_edits.remove(&key);
                match result {
                    Ok(tracks) => {
                        if let Some(playlist) = app
                            .playlists
                            .iter_mut()
                            .find(|p| p.kind == kind && p.owner_uid.unwrap_or(owner) == owner)
                        {
                            playlist.track_count = tracks.len() as i64;
                        }
                        app.view.catalog_cache.save_playlist(key, &tracks);
                        app.view.catalog_cache.save_playlist_index(&app.playlists);
                        if app.page == Page::Library {
                            app.content.library.replace_playlist(kind, &tracks);
                        }
                        if app.page == Page::Playlist(owner, kind) {
                            app.rev += 1;
                            app.loading = false;
                            app.view.refreshing_catalog = false;
                            app.content.tracks = tracks;
                        }
                    }
                    Err(error) => app.error = error,
                }
            },
        );
    }

    fn censor_menu(&mut self, ui: &mut Ui, t: &TrackDto) {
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

use super::*;

impl App {
    pub(in crate::ui) fn rows(&mut self, ui: &mut Ui) {
        self.rows_limited(ui, usize::MAX);
    }

    pub(in crate::ui) fn rows_limited(&mut self, ui: &mut Ui, limit: usize) {
        let ids = matching_rows(&self.content.tracks, &self.filter, limit);
        self.rows_indexed(ui, &ids);
    }

    pub(in crate::ui) fn rows_indexed(&mut self, ui: &mut Ui, ids: &[usize]) {
        if ids.is_empty() {
            if !self.loading && self.error.is_empty() {
                label(
                    ui,
                    match self.page {
                        Page::Queue if !self.filter.trim().is_empty() => "Ничего не найдено",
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
        let show_album=w>=510.;
        let title_end=if show_album{w*0.57}else{(w-100.).max(114.)};
        if self.page != Page::Search {
            let (r, _) = ui.allocate_exact_size(vec2(w, 20.), Sense::hover());
            for (x, caption) in [
                (9., "#"),
                (88., "Название"),
                (title_end, if show_album{"Альбом"}else{""}),
                (w - 52., "Время"),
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
            let Some(t) = self.content.tracks.get(i).cloned() else { break };
            self.request_ai_mark(&t);
            let is_ai = slopless::is_ai(&t);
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
                    studio::corners().rows,
                    (if hover { surface_hover() } else { surface() }).gamma_multiply(opacity),
                );
            }
            let disliked = self.is_disliked(&t.id);
            let txt =
                |dx: f32, dy: f32, width: f32, s: &str, size: f32, heavy: bool, c: Color32| {
                    let c = if disliked { c.gamma_multiply(if hover { 0.75 } else { 0.42 }) } else { c };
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
            let title_width = (title_end - 96. - if disliked { 18. } else { 0. } - if is_ai { 28. } else { 0. }).max(1.);
            let title_width_actual = if disliked || is_ai || hover {
                ui.painter().layout_no_wrap(t.title.clone(), font(13., true), ink()).size().x
            } else {0.};
            let title_used=title_width_actual.min(title_width);
            if hover && title_width_actual>title_width && ui.input(|i|i.pointer.hover_pos().is_some_and(|pt|pt.x>=x+88. && pt.x<x+title_end)){
                res.clone().on_hover_text(&t.title);
            }
            let badges_left = x + 88. + title_used + 4.;
            txt(
                88.,
                -9.,
                title_width,
                &t.title,
                13.,
                true,
                if active { a } else { ink() },
            );
            if disliked {
                let badge = Rect::from_center_size(pos2(badges_left + 8., y - 9.), vec2(16., 16.));
                ui.painter().text(badge.center(), Align2::CENTER_CENTER, THUMBS_DOWN, font(13., false), ink_dim());
                ui.interact(badge, res.id.with("disliked-mark"), Sense::hover())
                    .on_hover_text("Отмечен как «Не нравится»");
            }
            if is_ai {
                let offset = if disliked { 18. } else { 0. };
                let badge = Rect::from_center_size(pos2(badges_left + offset + 11.5, y - 9.), vec2(23., 16.));
                ui.painter().text(badge.center(), Align2::CENTER_CENTER, "AI", font(11., true), ink_dim());
                ui.interact(badge, res.id.with("slopless-ai"), Sense::hover())
                    .on_hover_text("Помечено как AI-музыка (данные Slopless)");
            }
            txt(88., 9., title_end - 96., &artist(&t), 12., false, ink_dim());
            if show_album {txt(
                title_end,
                0.,
                w-title_end-105.,
                if self.page == Page::Search && t.id.starts_with("local:") {
                    "На устройстве"
                } else {
                    t.album_title.as_deref().unwrap_or("")
                },
                12.,
                false,
                ink_dim(),
            );}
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
                    .corner_radius(studio::corners().covers)
                    .paint_at(ui, art)
            } else {
                ui.painter().rect_filled(art, studio::corners().covers, divider());
                txt(51., 0., 24., MUSIC_NOTES_SIMPLE, 16., false, ink_dim())
            }
            if play_clicked && !action_used {
                if let Some(pt) = res.interact_pointer_pos() {
                    if show_album && pt.x >= x + title_end && pt.x < x + w - 105. && self.route_text(&t, true) {
                        return;
                    }
                    if pt.x >= x + 88. && pt.x < x + title_end && self.route_text(&t, pt.y < y) {
                        return;
                    }
                }
                let different_selection = self.page == Page::Liked && active
                    && (self.player.wave.is_some() || self.player.index != k
                        || self.player.queue.iter().map(|t| &t.id)
                            .ne(ids.iter().map(|&row| &self.content.tracks[row].id)));
                if active && !different_selection {
                    self.toggle()
                } else if matches!(self.page, Page::Library | Page::Liked) {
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
}

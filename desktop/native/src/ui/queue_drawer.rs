use super::*;

impl App {
    pub(super) fn queue_drawer(&mut self, ctx: &Context) {
        SidePanel::right("queue-drawer")
            .exact_width((ctx.screen_rect().width() * 0.29).clamp(260., 350.))
            .resizable(false)
            .frame(panel().inner_margin(12))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    label(ui, "СЕЙЧАС ИГРАЕТ", 11., true, ink_dim());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon(ui, X, "Закрыть очередь", ink_dim()) {
                            self.view.drawer = false;
                        }
                        if self.uid > 0 {
                            self.device_queue_menu(ui);
                        }
                    });
                });
                if let Some(track) = self.current().cloned() {
                    let size = ui.available_width().min((ctx.screen_rect().height() * 0.36).min((ui.available_height()-274.).max(60.)));
                    ui.vertical_centered(|ui| {
                        if self
                            .cover(ui, track.cover_url.as_deref(), size, false)
                            .clicked()
                        {
                            if let Some(url) = track
                                .cover_url_large
                                .clone()
                                .or_else(|| track.cover_url.clone())
                            {
                                self.open_artwork(&track.title, [url]);
                            }
                        }
                    });
                    ui.add_space(8.);
                    self.links(ui, &track, 16., 13.);
                } else {
                    label(ui, "Ничего не играет", 14., false, ink_dim());
                }
                ui.add_space(18.);
                let total = self.player.queue.len();
                let active = self.player.index;
                ui.horizontal(|ui| {
                    label(ui, "ОЧЕРЕДЬ", 11., true, ink_dim());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if total > 0 {
                            label(
                                ui,
                                format!("{} / {total}", (active + 1).min(total)),
                                11.,
                                true,
                                ink_dim(),
                            );
                            if icon(ui, LIST_PLUS, "Сохранить очередь в плейлист", ink_dim())
                            {
                                self.view.queue_playlist_tracks =
                                    Some(queue_playlist::entries(&self.player.queue));
                                self.view.create = true;
                            }
                        }
                    });
                });
                ui.add_space(6.);
                if total == 0 {
                    label(ui, "Очередь пуста", 13., false, ink_dim());
                    return;
                }
                let changed = ui
                    .horizontal(|ui| {
                        let mut changed = field(
                            ui,
                            &mut self.view.queue_filter,
                            "\u{e001} Найти в очереди",
                            ui.available_width() - 38.,
                            false,
                        )
                        .changed();
                        if !self.view.queue_filter.is_empty() && icon(ui, X, "Очистить поиск", ink_dim()) {
                            self.view.queue_filter.clear();
                            changed = true;
                        }
                        changed
                    })
                    .inner;
                let filtered = !self.view.queue_filter.trim().is_empty();
                let matches = filtered.then(|| {
                    track_list::matching_rows(&self.player.queue, &self.view.queue_filter, total)
                });
                let count = matches.as_ref().map_or(total, Vec::len);
                if count == 0 {
                    ui.add_space(12.);
                    ui.vertical_centered(|ui| {
                        label(ui, "Ничего не найдено", 14., true, ink());
                        if pill(ui,"Показать всю очередь",false){
                            self.view.queue_filter.clear();
                            ctx.data_mut(|d|d.remove::<usize>(Id::new("queue-drawer-active")));
                        }
                    });
                    return;
                }
                let row_height = 47.;
                let last = ctx.data_mut(|data| {
                    let id = Id::new("queue-drawer-active");
                    let last = data.get_temp::<usize>(id);
                    data.insert_temp(id, active);
                    last
                });
                let mut scroll = ScrollArea::vertical().id_salt("queue-list");
                if filtered && changed {
                    scroll = scroll.vertical_scroll_offset(0.);
                } else if !filtered && (changed || last != Some(active)) {
                    let stride = row_height + ui.spacing().item_spacing.y;
                    scroll = scroll.vertical_scroll_offset(
                        (active as f32 * stride - ui.available_height() * 0.4).max(0.),
                    );
                }
                scroll.show_rows(ui, row_height, count, |ui, range| {
                    for row in range {
                        let i = matches.as_ref().map_or(row, |ids| ids[row]);
                        let track = self.player.queue[i].clone();
                        let selected = i == active;
                        let (rect, response) = ui.allocate_exact_size(
                            vec2(ui.available_width(), row_height),
                            Sense::click(),
                        );
                        if selected || response.hovered() {
                            ui.painter().rect_filled(rect, 9., surface_hover());
                        }
                        let art = Rect::from_min_size(
                            rect.left_center() + vec2(7., -17.),
                            vec2(34., 34.),
                        );
                        let placeholder = || {
                            ui.painter().rect_filled(art, 7., surface());
                            ui.painter().text(
                                art.center(),
                                Align2::CENTER_CENTER,
                                MUSIC_NOTES_SIMPLE,
                                font(14., false),
                                ink_dim(),
                            );
                        };
                        if let Some(texture) =
                            track.cover_url.as_deref().and_then(|url| self.art(url))
                        {
                            ui.painter().add(
                                egui::epaint::RectShape::filled(art, 7., Color32::WHITE)
                                    .with_texture(
                                        texture,
                                        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                                    ),
                            );
                        } else {
                            placeholder();
                        }
                        let title_color = if selected {
                            self.accent()
                        } else if i < active {
                            ink_dim()
                        } else {
                            ink()
                        };
                        let text_width = (rect.width() - 74.).max(1.);
                        for (value, size, tint, offset) in [
                            (track.title.clone(), 13., title_color, -16.),
                            (artist(&track), 11., ink_dim(), 2.),
                        ] {
                            let galley = WidgetText::from(
                                RichText::new(value).font(font(size, false)).color(tint),
                            )
                            .into_galley(
                                ui,
                                Some(TextWrapMode::Truncate),
                                text_width,
                                FontSelection::Default,
                            );
                            ui.painter().galley(
                                rect.left_center() + vec2(50., offset),
                                galley,
                                tint,
                            );
                        }
                        if selected || response.hovered() {
                            ui.painter().text(
                                rect.right_center() - vec2(13., 0.),
                                Align2::CENTER_CENTER,
                                if selected && self.playing() {
                                    PAUSE_FILL
                                } else {
                                    PLAY_FILL
                                },
                                font(12., false),
                                title_color,
                            );
                        }
                        if response.clicked() {
                            if selected {
                                self.toggle()
                            } else {
                                self.play(i)
                            }
                        }
                        let response = if response.hovered(){
                            response.on_hover_text(format!("{} — {}",artist(&track),track.title))
                        }else{response};
                        self.track_menu(response, &track, None);
                    }
                });
            });
    }
}

use super::*;

impl App {
    pub(super) fn recent_shelf(&mut self, ui: &mut Ui, recent: &[Play]) {
        ui.add_space(24.);
        let mut history = false;
        ui.horizontal(|ui| {
            label(ui, "Недавно слушали", 18., true, ink());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                history = home_link(ui, &format!("Вся история  {ARROW_RIGHT}"), None);
            });
        });
        if history {
            self.open(Page::Stats, "Статистика");
            self.tab = 1;
            return;
        }
        ui.add_space(12.);
        if recent.is_empty() {
            label(ui, "Тут появится то, что послушаешь", 13., false, ink_dim());
            return;
        }
        let width = grid_width(ui.available_width(), 2);
        for row in recent.chunks_exact(2) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = HOME_GAP;
                for play in row {
                    if let Some(on_art) = self.home_row(
                        ui,
                        width,
                        HomeRow {
                            title: &play.title,
                            subtitle: &play.by,
                            cover: play.cover.as_deref(),
                            round: false,
                            fallback: MUSIC_NOTES_SIMPLE,
                            tint: surface_hover(),
                            art_size: 48.,
                            playlist: None,
                            wheel: None,
                        },
                    ) {
                        if on_art {
                            self.play_recent(play);
                        } else if let Some(album) = &play.album_id {
                            self.open(Page::Album(album.clone()), "Релиз");
                        } else if !play.artist_id.is_empty() {
                            self.open(Page::Artist(play.artist_id.clone()), &play.by);
                        } else {
                            self.play_recent(play);
                        }
                    }
                }
            });
            if self.page != Page::Home {
                return;
            }
        }
    }

    pub(super) fn wheel_shelf(&mut self, ui: &mut Ui, waves: bool) {
        if self.uid == 0 {
            return;
        }
        let items: Vec<_> = self
            .view
            .wheel
            .items
            .iter()
            .filter(|item| item.station.is_some() == waves)
            .cloned()
            .collect();
        if !waves && items.is_empty() {
            return;
        }
        let columns = grid_columns(ui.available_width(), if waves { 196. } else { 142. });
        let width = grid_width(ui.available_width(), columns);
        let (section, title, link, per_page) = if waves {
            ("mixes", "Миксы", (!items.is_empty()).then_some("Все миксы"), columns * 2)
        } else {
            ("picks", "Рекомендации", None, columns)
        };
        let generation_id = ui.id().with(("wheel-generation", section));
        let changed = ui.data_mut(|data| {
            let changed = data.get_temp::<u64>(generation_id) != Some(self.view.wheel.revision);
            data.insert_temp(generation_id, self.view.wheel.revision);
            changed
        });
        if changed {
            let id = ui.id().with(("home-shelf-page", section));
            ui.data_mut(|data| data.insert_temp(id, 0usize));
        }
        let (range, all) = home_shelf(ui, section, title, link, items.len(), per_page);
        if all {
            self.open(Page::Wave, "Моя волна");
            return;
        }
        if waves {
            if let Some(notice) = self.view.wheel.notice {
                label(ui, notice, 13., false, ink_dim());
            } else if items.is_empty() && !self.view.wheel.loading {
                label(ui, "Миксов пока нет", 13., false, ink_dim());
            }
        }
        for row in items[range].chunks(columns) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = HOME_GAP;
                for item in row {
                    let description = item.description.as_deref().unwrap_or(if waves {
                        "Моя волна"
                    } else {
                        ""
                    });
                    let clicked = if waves {
                        self.home_row(
                            ui,
                            width,
                            HomeRow {
                                title: &item.name,
                                subtitle: description,
                                cover: item.cover_url.as_deref(),
                                fallback: WAVE_SINE,
                                tint: home_color(item.color.as_deref()).unwrap_or(surface_hover()),
                                round: true,
                                art_size: 52.,
                                playlist: None,
                                wheel: item.feedback.as_ref(),
                            },
                        )
                        .map(|_| true)
                    } else {
                        self.home_album_card_with_feedback(
                            ui, width, &item.name, description, item.cover_url.as_deref(), item.feedback.as_ref(),
                        )
                    };
                    if let Some(play) = clicked {
                        self.view.wheel.feedback(item.feedback.as_ref(), true);
                        match (item.kind.as_str(), play) {
                            ("album", true) => self.play_home_album(item.id.clone()),
                            ("album", false) => self.open(Page::Album(item.id.clone()), &item.name),
                            ("artist", true) => {
                                self.open_station(format!("artist:{}", item.id), &item.name)
                            }
                            ("artist", false) => {
                                self.open(Page::Artist(item.id.clone()), &item.name)
                            }
                            _ => {
                                if let Some(station) = &item.station {
                                    self.open_station(station.clone(), &item.name);
                                }
                            }
                        }
                    }
                }
            });
            if self.page != Page::Home {
                break;
            }
        }
    }

    pub(super) fn compact_playlists(&mut self, ui: &mut Ui) {
        let visible = self.playlist_indices(false);
        if visible.is_empty() {
            return;
        }
        let columns = grid_columns(ui.available_width(), 196.);
        let width = grid_width(ui.available_width(), columns);
        let (range, all) = home_shelf(
            ui,
            "playlists",
            "Плейлисты",
            Some("Все плейлисты"),
            visible.len(),
            columns * 2,
        );
        if all {
            self.open(Page::Collection, "Коллекция");
            return;
        }
        let playlists: Vec<_> = visible[range].iter().map(|&i| self.playlists[i].clone()).collect();
        for row in playlists.chunks(columns) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = HOME_GAP;
                for playlist in row {
                    let owner = playlist.owner_uid.unwrap_or(self.uid);
                    let subtitle = track_count(playlist.track_count);
                    if let Some(on_art) = self.home_row(
                        ui,
                        width,
                        HomeRow {
                            title: &playlist.title,
                            subtitle: &subtitle,
                            cover: playlist.cover_url.as_deref(),
                            fallback: QUEUE,
                            tint: surface_hover(),
                            round: false,
                            art_size: 52.,
                            playlist: Some((owner, playlist.kind)),
                            wheel: None,
                        },
                    ) {
                        if on_art {
                            self.play_playlist(owner, playlist.kind);
                        } else {
                            self.open(Page::Playlist(owner, playlist.kind), &playlist.title);
                        }
                    }
                }
            });
            if self.page != Page::Home {
                break;
            }
        }
    }

    pub(super) fn release_shelf(&mut self, ui: &mut Ui) {
        if self.content.albums.is_empty() {
            return;
        }
        let columns = grid_columns(ui.available_width(), 142.);
        let width = grid_width(ui.available_width(), columns);
        let (range, _) = home_shelf(
            ui,
            "releases",
            "Новые релизы",
            None,
            self.content.albums.len(),
            columns,
        );
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = HOME_GAP;
            for album in self.content.albums[range].to_vec() {
                let year = album.year.map(|year| year.to_string()).unwrap_or_default();
                let subtitle = if album.artist.is_empty() {
                    &year
                } else {
                    &album.artist
                };
                if let Some(play) = self.home_album_card(
                    ui,
                    width,
                    &album.title,
                    subtitle,
                    album.cover_url.as_deref(),
                ) {
                    if play {
                        self.play_home_album(album.id);
                    } else {
                        self.open(Page::Album(album.id), &album.title);
                        break;
                    }
                }
            }
        });
    }

    pub(super) fn home_album_card(
        &mut self,
        ui: &mut Ui,
        width: f32,
        title: &str,
        subtitle: &str,
        cover: Option<&str>,
    ) -> Option<bool> {
        self.home_album_card_with_feedback(ui, width, title, subtitle, cover, None)
    }

    fn home_album_card_with_feedback(
        &mut self,
        ui: &mut Ui,
        width: f32,
        title: &str,
        subtitle: &str,
        cover: Option<&str>,
        feedback: Option<&WheelItemRef>,
    ) -> Option<bool> {
        let (rect, response) = ui.allocate_exact_size(vec2(width, width + 44.), Sense::click());
        let art = Rect::from_min_size(rect.min + vec2(4., 4.), Vec2::splat((width - 8.).max(1.)));
        let play = Rect::from_center_size(art.right_bottom() - vec2(25., 25.), Vec2::splat(34.));
        if ui.is_rect_visible(rect) {
            self.view.wheel.feedback(feedback, false);
            if response.hovered() || response.has_focus() {
                ui.painter().rect_filled(rect, studio::corners().cards, surface());
            }
            self.paint_home_art(
                ui,
                art,
                cover,
                studio::corners().cards as f32,
                surface_hover(),
                MUSIC_NOTES_SIMPLE,
            );
            if response.hovered() || response.has_focus() {
                let accent = self.accent();
                ui.painter().circle_filled(play.center(), 17., accent);
                ui.painter().text(
                    play.center(),
                    Align2::CENTER_CENTER,
                    PLAY_FILL,
                    font(15., false),
                    accent_text(accent),
                );
            }
            home_tile_text(ui, rect, art.left(), art.bottom() + 17., title, subtitle);
        }
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Link, true, title));
        let response = response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(title);
        response.clicked().then(|| {
            response
                .interact_pointer_pos()
                .is_some_and(|point| play.contains(point))
        })
    }

    fn home_row(&mut self, ui: &mut Ui, width: f32, item: HomeRow<'_>) -> Option<bool> {
        let (rect, response) =
            ui.allocate_exact_size(vec2(width, item.art_size + 12.), Sense::click());
        let art = Rect::from_center_size(
            rect.left_center() + vec2(4. + item.art_size / 2., 0.),
            Vec2::splat(item.art_size),
        );
        let radius = if item.round {
            item.art_size / 2.
        } else {
            studio::corners().cards as f32
        };
        if ui.is_rect_visible(rect) {
            self.view.wheel.feedback(item.wheel, false);
            let highlighted = response.hovered() || response.has_focus();
            if highlighted {
                ui.painter().rect_filled(rect, studio::corners().cards, surface());
            }
            self.paint_home_art(ui, art, item.cover, radius, item.tint, item.fallback);
            if highlighted {
                ui.painter()
                    .rect_filled(art, radius, Color32::from_black_alpha(128));
                ui.painter().text(
                    art.center(),
                    Align2::CENTER_CENTER,
                    PLAY_FILL,
                    font(17., false),
                    ink(),
                );
            }
            home_tile_text(
                ui,
                rect,
                art.right() + 12.,
                rect.center().y - 9.,
                item.title,
                item.subtitle,
            );
        }
        if let Some((owner, kind)) = item.playlist {
            let pin = super::pins::SidebarPin::playlist(owner, kind, item.title, item.cover);
            response.context_menu(|ui| self.sidebar_pin_menu(ui, pin));
        }
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Link, true, item.title));
        let response = response
            .on_hover_text(item.title)
            .on_hover_cursor(CursorIcon::PointingHand);
        response.clicked().then(|| {
            response
                .interact_pointer_pos()
                .is_some_and(|point| art.contains(point))
        })
    }

    fn paint_home_art(
        &mut self,
        ui: &Ui,
        rect: Rect,
        cover: Option<&str>,
        radius: f32,
        tint: Color32,
        fallback: &str,
    ) {
        if let Some(texture) = cover.and_then(|url| self.art(url)) {
            Image::new((texture, rect.size()))
                .corner_radius(radius)
                .paint_at(ui, rect);
        } else {
            ui.painter().rect_filled(rect, radius, tint);
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                fallback,
                font(20., false),
                ink_dim(),
            );
        }
    }
}

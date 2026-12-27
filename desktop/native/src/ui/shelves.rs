use super::*;

const HOME_GAP: f32 = 18.;

struct HomeRow<'a> {
    title: &'a str,
    subtitle: &'a str,
    cover: Option<&'a str>,
    fallback: &'a str,
    tint: Color32,
    round: bool,
    art_size: f32,
}

fn grid_columns(width: f32, minimum: f32) -> usize {
    (((width + HOME_GAP) / (minimum + HOME_GAP)).floor() as usize).clamp(1, 12)
}

fn grid_width(width: f32, columns: usize) -> f32 {
    ((width - HOME_GAP * (columns - 1) as f32) / columns as f32).max(1.)
}

fn track_count(count: i64) -> String {
    let noun = match (count % 100, count % 10) {
        (11..=14, _) => "треков",
        (_, 1) => "трек",
        (_, 2..=4) => "трека",
        _ => "треков",
    };
    format!("{count} {noun}")
}

pub(super) fn home_color(value: Option<&str>) -> Option<Color32> {
    let hex = value?.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let rgb = u32::from_str_radix(hex, 16).ok()?;
    Some(Color32::from_rgb(
        (rgb >> 16) as u8,
        (rgb >> 8) as u8,
        rgb as u8,
    ))
}

fn home_tile_text(ui: &Ui, rect: Rect, left: f32, y: f32, title: &str, subtitle: &str) {
    let available = (rect.right() - left - 4.).max(1.);
    for (text, weight, size, tint, offset) in [
        (title, true, 13., ink(), 0.),
        (subtitle, false, 12., ink_dim(), 17.),
    ] {
        let mut job =
            egui::text::LayoutJob::simple_singleline(text.into(), font(size, weight), tint);
        job.wrap.max_width = available;
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        let galley = ui.painter().layout_job(job);
        ui.painter()
            .galley(pos2(left, y + offset - galley.size().y / 2.), galley, tint);
    }
}

fn chevron(ui: &Ui, center: Pos2, right: bool, tint: Color32) {
    let direction = if right { 1. } else { -1. };
    let tip = center + vec2(2.5 * direction, 0.);
    let start = center - vec2(2.5 * direction, 0.);
    let stroke = Stroke::new(1_f32, tint);
    ui.painter()
        .line_segment([start - vec2(0., 4.5), tip], stroke);
    ui.painter()
        .line_segment([tip, start + vec2(0., 4.5)], stroke);
}

pub(super) fn home_link(ui: &mut Ui, text: &str, all: Option<&str>) -> bool {
    let galley = ui
        .painter()
        .layout_no_wrap(text.into(), font(13., false), Color32::PLACEHOLDER);
    let extra = if all.is_some() { 13. } else { 0. };
    let (rect, response) =
        ui.allocate_exact_size(vec2(galley.size().x + extra, 24.), Sense::click());
    let tint = if response.hovered() || response.has_focus() {
        ink()
    } else {
        ink_dim()
    };
    ui.painter().galley(
        rect.left_center() - vec2(0., galley.size().y * 0.5),
        galley,
        tint,
    );
    if all.is_some() {
        chevron(ui, rect.right_center() - vec2(4., 0.), true, tint);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Link, true, all.unwrap_or(text)));
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn home_shelf(
    ui: &mut Ui,
    key: &str,
    title: &str,
    view_all: Option<&str>,
    count: usize,
    per_page: usize,
) -> (std::ops::Range<usize>, bool) {
    ui.add_space(24.);
    let pages = count.div_ceil(per_page).max(1);
    let id = ui.id().with(("home-shelf-page", key));
    let mut page = ui
        .data_mut(|data| data.get_temp::<usize>(id).unwrap_or(0))
        .min(pages - 1);
    let mut all = false;
    ui.horizontal(|ui| {
        label(ui, title, 18., true, ink());
        if view_all.is_some() {
            ui.add_space(4.);
            all = home_link(ui, "Все", view_all);
        }
        if pages > 1 {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let arrow = |ui: &mut Ui, right: bool, enabled: bool| {
                    let tip = if right {
                        "Следующая страница"
                    } else {
                        "Предыдущая страница"
                    };
                    let (rect, response) = ui
                        .add_enabled_ui(enabled, |ui| {
                            ui.allocate_exact_size(vec2(26., 26.), Sense::click())
                        })
                        .inner;
                    let tint = if !enabled {
                        ink_muted()
                    } else if response.hovered() || response.has_focus() {
                        ink()
                    } else {
                        ink_dim()
                    };
                    if enabled && response.hovered() {
                        ui.painter().circle_filled(rect.center(), 13., surface());
                    }
                    chevron(ui, rect.center(), right, tint);
                    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, tip));
                    response
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text(tip)
                        .clicked()
                };
                if arrow(ui, true, page + 1 < pages) {
                    page += 1;
                }
                if arrow(ui, false, page > 0) {
                    page -= 1;
                }
                label(ui, format!("{} / {pages}", page + 1), 12., false, ink_dim());
            });
        }
    });
    ui.data_mut(|data| data.insert_temp(id, page));
    ui.add_space(12.);
    (page * per_page..((page + 1) * per_page).min(count), all)
}

impl App {
    pub(super) fn home_history(&self) -> Vec<Play> {
        let mut seen = HashSet::new();
        self.prefs
            .stats
            .iter()
            .rev()
            .filter(|p| {
                p.seconds >= 20.
                    && !p.id.starts_with("local:")
                    && !p.id.starts_with("neuro:")
                    && seen.insert(p.id.as_str())
            })
            .take(14)
            .cloned()
            .collect()
    }

    pub(super) fn play_recent(&mut self, play: &Play) {
        let api = self.api.clone();
        let id = play.id.clone();
        self.play_home_tracks(async move { api.tracks_by_ids(&[id]).await });
    }

    fn play_home_album(&mut self, id: String) {
        let api = self.api.clone();
        self.play_home_tracks(async move { api.album(&id).await.map(|album| album.tracks) });
    }

    fn play_home_tracks(
        &mut self,
        tracks: impl std::future::Future<Output = Result<Vec<TrackDto>, String>> + Send + 'static,
    ) {
        let auth = self.auth_rev;
        let serial = self.player.serial;
        self.view.playlist_play_rev += 1;
        let revision = self.view.playlist_play_rev;
        self.task(tracks, move |app, result| {
            if auth == app.auth_rev
                && serial == app.player.serial
                && revision == app.view.playlist_play_rev
            {
                match result {
                    Ok(tracks) if !tracks.is_empty() => {
                        app.player.queue = tracks;
                        app.player.wave = None;
                        app.player.fetching = false;
                        app.play(0);
                    }
                    Ok(_) => app.error = "Трек недоступен".into(),
                    Err(error) => app.error = error,
                }
            }
        });
    }

    pub(super) fn home_page(&mut self, ui: &mut Ui) {
        use chrono::Timelike;
        let greeting = match chrono::Local::now().hour() {
            0..=5 => "доброй ночи",
            6..=11 => "доброе утро",
            12..=17 => "добрый день",
            _ => "добрый вечер",
        };
        let mut destination = None;
        ui.horizontal(|ui| {
            label(ui, greeting, 28., true, ink());
            if ui.available_width() >= 160. {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if home_link(ui, "Поиск", None) {
                        destination = Some((Page::Search, "Поиск"));
                    }
                    ui.add_space(12.);
                    if home_link(ui, "Коллекция", None) {
                        destination = Some((Page::Collection, "Коллекция"));
                    }
                });
            }
        });
        if let Some((page, title)) = destination {
            self.open(page, title);
            return;
        }

        ui.add_space(18.);
        let recent = self.home_history();
        let available = ui.available_width();
        let height = (ui.ctx().screen_rect().height() * 0.19).clamp(120., 184.);
        if self.current().is_some() || !recent.is_empty() {
            let feature = recent.first();
            if available >= 640. {
                let half = (available - 24.) / 2.;
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 24.;
                    ui.allocate_ui_with_layout(
                        vec2(half, height),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(half);
                            self.resume_card(ui, feature, height);
                        },
                    );
                    ui.allocate_ui_with_layout(
                        vec2(half, height),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(half);
                            self.home_wave(
                                ui,
                                height,
                                feature.and_then(|play| play.cover.as_deref()),
                            );
                        },
                    );
                });
            } else {
                self.resume_card(ui, feature, height);
                ui.add_space(12.);
                self.home_wave(ui, height, feature.and_then(|play| play.cover.as_deref()));
            }
        } else {
            self.home_wave(ui, height, None);
        }
        if self.page != Page::Home {
            return;
        }

        ui.add_space(17.);
        line(ui);
        self.compact_playlists(ui);
        if self.page == Page::Home {
            self.release_shelf(ui);
        }
        if self.page == Page::Home {
            self.wheel_shelf(ui, true);
        }
        if self.page == Page::Home {
            self.neuro_cards(ui);
            self.recent_shelf(ui, &recent);
        }
        if self.page == Page::Home {
            self.wheel_shelf(ui, false);
        }
        ui.add_space(24.);
    }

    fn recent_shelf(&mut self, ui: &mut Ui, recent: &[Play]) {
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

    fn wheel_shelf(&mut self, ui: &mut Ui, waves: bool) {
        let items: Vec<_> = self
            .content
            .wheel
            .iter()
            .filter(|item| (item.kind == "wave") == waves)
            .filter(|item| !waves || item.station.as_ref().is_some_and(|id| !id.is_empty()))
            .filter(|item| {
                !waves
                    || !["встряхнуть", "назад к привычному"]
                        .iter()
                        .any(|hidden| item.name.to_lowercase().contains(hidden))
            })
            .cloned()
            .collect();
        if items.is_empty() {
            return;
        }
        let columns = grid_columns(ui.available_width(), if waves { 196. } else { 142. });
        let width = grid_width(ui.available_width(), columns);
        let (section, title, link, per_page) = if waves {
            ("mixes", "Миксы", Some("Все миксы"), columns * 2)
        } else {
            ("picks", "Рекомендации", None, columns)
        };
        let (range, all) = home_shelf(ui, section, title, link, items.len(), per_page);
        if all {
            for item in &items {
                if let Some(station) = &item.station {
                    if !self.view.stations.iter().any(|(id, _)| id == station) {
                        self.view
                            .stations
                            .push((station.clone(), item.name.clone()));
                    }
                }
            }
            self.open(Page::Wave, "Моя волна");
            return;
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
                            },
                        )
                        .map(|_| true)
                    } else {
                        self.home_album_card(
                            ui,
                            width,
                            &item.name,
                            description,
                            item.cover_url.as_deref(),
                        )
                    };
                    if let Some(play) = clicked {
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

    fn compact_playlists(&mut self, ui: &mut Ui) {
        if self.playlists.is_empty() {
            return;
        }
        let columns = grid_columns(ui.available_width(), 196.);
        let width = grid_width(ui.available_width(), columns);
        let (range, all) = home_shelf(
            ui,
            "playlists",
            "Плейлисты",
            Some("Все плейлисты"),
            self.playlists.len(),
            columns * 2,
        );
        if all {
            self.open(Page::Collection, "Коллекция");
            return;
        }
        for row in self.playlists[range].to_vec().chunks(columns) {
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

    fn release_shelf(&mut self, ui: &mut Ui) {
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

    fn home_album_card(
        &mut self,
        ui: &mut Ui,
        width: f32,
        title: &str,
        subtitle: &str,
        cover: Option<&str>,
    ) -> Option<bool> {
        let (rect, response) = ui.allocate_exact_size(vec2(width, width + 44.), Sense::click());
        let art = Rect::from_min_size(rect.min + vec2(4., 4.), Vec2::splat((width - 8.).max(1.)));
        let play = Rect::from_center_size(art.right_bottom() - vec2(25., 25.), Vec2::splat(34.));
        if ui.is_rect_visible(rect) {
            if response.hovered() || response.has_focus() {
                ui.painter().rect_filled(rect, ART_RADIUS, surface());
            }
            self.paint_home_art(
                ui,
                art,
                cover,
                ART_RADIUS as f32,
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
            ART_RADIUS as f32
        };
        if ui.is_rect_visible(rect) {
            let highlighted = response.hovered() || response.has_focus();
            if highlighted {
                ui.painter().rect_filled(rect, ART_RADIUS, surface());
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

    pub(super) fn cards(&mut self, ui: &mut Ui, artists: bool) {
        heading(
            ui,
            if artists {
                "Артисты"
            } else {
                "Альбомы"
            },
        );
        let mut open = None;
        ScrollArea::horizontal()
            .id_salt(("cards", artists))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let count = if artists {
                        self.content.artists.len()
                    } else {
                        self.content.albums.len()
                    };
                    for i in 0..count {
                        let (name, sub, url, page) = if artists {
                            let ar = &self.content.artists[i];
                            (
                                ar.name.clone(),
                                String::new(),
                                ar.cover_url.clone(),
                                Page::Artist(ar.id.clone()),
                            )
                        } else {
                            let al = &self.content.albums[i];
                            (
                                al.title.clone(),
                                al.artist.clone(),
                                al.cover_url.clone(),
                                Page::Album(al.id.clone()),
                            )
                        };
                        ui.allocate_ui_with_layout(
                            vec2(142., if artists { 170. } else { 190. }),
                            Layout::top_down(Align::Min),
                            |ui| {
                                if self
                                    .cover(ui, url.as_deref(), 142., artists)
                                    .on_hover_cursor(CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    open = Some((page, name.clone()))
                                }
                                label(ui, name, 13., true, ink());
                                if !artists {
                                    label(ui, sub, 12., false, ink_dim())
                                }
                            },
                        );
                        ui.add_space(8.);
                    }
                });
            });
        if let Some((p, name)) = open {
            self.open(p, &name)
        }
    }
    pub(super) fn artist_albums_grid(&mut self, ui: &mut Ui, limit: usize) {
        if self.content.albums.is_empty() {
            label(ui, "Нет альбомов", 14., false, ink_dim());
            return;
        }
        let columns = grid_columns(ui.available_width(), 142.);
        let width = grid_width(ui.available_width(), columns);
        let albums = self.content.albums[..self.content.albums.len().min(limit)].to_vec();
        let mut open = None;
        for row in albums.chunks(columns) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = HOME_GAP;
                for album in row {
                    if let Some(play) = self.home_album_card(
                        ui,
                        width,
                        &album.title,
                        &album.artist,
                        album.cover_url.as_deref(),
                    ) {
                        if play {
                            self.play_home_album(album.id.clone());
                        } else {
                            open = Some((album.id.clone(), album.title.clone()));
                        }
                    }
                }
            });
            if open.is_some() {
                break;
            }
        }
        if let Some((id, title)) = open {
            self.open(Page::Album(id), &title);
        }
    }

    pub(super) fn playlist_cards(&mut self, ui: &mut Ui) {
        ScrollArea::horizontal()
            .id_salt("playlists")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for i in 0..self.playlists.len() {
                        let p = self.playlists[i].clone();
                        ui.allocate_ui_with_layout(
                            vec2(142., 173.),
                            Layout::top_down(Align::Min),
                            |ui| {
                                let art = self
                                    .cover(ui, p.cover_url.as_deref(), 142., false)
                                    .on_hover_cursor(CursorIcon::PointingHand);
                                let title = ui
                                    .add(
                                        Label::new(
                                            RichText::new(&p.title)
                                                .font(font(13., true))
                                                .color(ink()),
                                        )
                                        .truncate()
                                        .sense(Sense::click()),
                                    )
                                    .on_hover_cursor(CursorIcon::PointingHand);
                                let center = art.rect.right_bottom() - vec2(27., 27.);
                                let play = Rect::from_center_size(center, Vec2::splat(42.));
                                let fade = ui.ctx().animate_bool_with_time(
                                    art.id.with("playlist-play"),
                                    art.hovered() || title.hovered(),
                                    ui.style().animation_time,
                                );
                                if fade > 0.001 {
                                    ui.painter().circle_filled(
                                        center,
                                        21.,
                                        self.accent().gamma_multiply(fade),
                                    );
                                    ui.painter().text(
                                        center,
                                        Align2::CENTER_CENTER,
                                        PLAY_FILL,
                                        font(20., false),
                                        Color32::BLACK.gamma_multiply(fade),
                                    );
                                }
                                if art.clicked() || title.clicked() {
                                    let owner = p.owner_uid.unwrap_or(self.uid);
                                    if art
                                        .interact_pointer_pos()
                                        .is_some_and(|pt| play.contains(pt))
                                    {
                                        self.play_playlist(owner, p.kind);
                                    } else {
                                        self.open(Page::Playlist(owner, p.kind), &p.title);
                                    }
                                }
                            },
                        );
                        ui.add_space(8.);
                    }
                });
            });
    }
}

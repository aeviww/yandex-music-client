use super::*;

impl App {
    pub(super) fn content(&mut self, ui: &mut Ui) {
        if self.page == Page::Stats {
            self.statistics(ui);
            return;
        }
        let page = self.page.clone();
        let a = self.accent();
        if self.loading && !matches!(page, Page::Search | Page::Library) {
            self.page_skeleton(ui);
            return;
        }
        if !self.error.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(Color32::LIGHT_RED, &self.error);
                if icon(ui, X, "Скрыть", ink_dim()) {
                    self.error.clear()
                }
            });
        }
        if matches!(
            page,
            Page::Playlist(..) | Page::Album(_) | Page::Liked | Page::Artist(_)
        ) {
            let url = self.content.cover.clone().or_else(|| {
                self.content
                    .tracks
                    .first()
                    .and_then(|t| t.cover_url.clone())
            });
            ui.horizontal(|ui| {
                let side = if matches!(page, Page::Artist(_)) {
                    let screen = ui.ctx().screen_rect();
                    (screen.width() * 0.22)
                        .min(screen.height() * 0.32)
                        .min(220.)
                } else {
                    178.
                };
                let side = side.min((ui.available_width() * 0.4).max(54.));
                let artwork = self.cover(ui, url.as_deref(), side, matches!(page, Page::Artist(_)));
                if let Some(pin) = self.catalog_pin_for_page() {
                    artwork.context_menu(|ui| self.sidebar_pin_menu(ui, pin));
                }
                if url.is_some() && artwork.on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text("Открыть изображение").clicked()
                {
                    let title = self.content.title.clone();
                    let photos = self.content.photos.clone();
                    self.open_artwork(&title, if photos.is_empty() {
                        url.clone().into_iter().collect()
                    } else {
                        photos
                    });
                }
                ui.add_space(14.);
                ui.vertical(|ui| {
                    ui.add_space(
                        if matches!(page, Page::Playlist(..) | Page::Album(_) | Page::Liked) {
                            34.
                        } else {
                            20.
                        },
                    );
                    let artist_caption = if self.content.genres.is_empty() {
                        "Артист".to_string()
                    } else {
                        format!("Артист  ·  {}", self.content.genres)
                    };
                    label(
                        ui,
                        match page {
                            Page::Album(_) => "Релиз",
                            Page::Artist(_) => artist_caption.as_str(),
                            Page::Liked => "КОЛЛЕКЦИЯ",
                            _ => "ПЛЕЙЛИСТ",
                        },
                        11.,
                        false,
                        ink_dim(),
                    );
                    label(
                        ui,
                        &self.content.title,
                        if matches!(page, Page::Artist(_)) {
                            40.
                        } else {
                            32.
                        },
                        true,
                        ink(),
                    );
                    let minutes = self
                        .content
                        .tracks
                        .iter()
                        .filter_map(|t| t.duration_ms)
                        .sum::<i64>()
                        / 60000;
                    label(
                        ui,
                        if matches!(page, Page::Artist(_) | Page::Album(_)) {
                            self.content.details.clone()
                        } else {
                            format!(
                                "{} треков  ·  {} ч {} мин",
                                self.content.tracks.len(),
                                minutes / 60,
                                minutes % 60
                            )
                        },
                        13.,
                        false,
                        ink_dim(),
                    );
                    if !self.content.related_artists.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            for artist in self.content.related_artists.clone() {
                                if ui.link(&artist.name).clicked() {
                                    self.open(Page::Artist(artist.id), &artist.name);
                                }
                            }
                        });
                    }
                    ui.add_space(14.);
                    ui.horizontal_wrapped(|ui| {
                        let pending = matches!(&page, Page::Artist(id)
                            if self.view.artist_play_pending.as_ref().is_some_and(|(loading, _)| id == loading));
                        let play_label = if pending { "Загружаем…".to_owned() } else { format!("{PLAY_FILL}  Слушать") };
                        let play = ui.add_enabled_ui(!pending, |ui| {
                            btn(ui, &play_label,
                                112., 33., a, accent_text(a), 13.).clicked()
                        }).inner;
                        let shuffle = ui.add_enabled_ui(!pending, |ui| {
                            (!self.content.tracks.is_empty() || matches!(page, Page::Artist(_)))
                                && outline_button(ui, &format!("{SHUFFLE}  Перемешать"), 126.)
                        }).inner;
                        if play || shuffle {
                            if let Page::Artist(id) = &page {
                                self.play_artist(id, shuffle);
                            } else if !self.content.tracks.is_empty() {
                                self.player.shuffle = shuffle;
                                let first = if shuffle {
                                    rand::random::<usize>() % self.content.tracks.len()
                                } else if let Page::Playlist(owner, kind) = page {
                                    self.playlist_track_pins((owner, kind))
                                        .and_then(|pins| self.content.tracks.iter().position(|track| pins.contains(&track.id)))
                                        .unwrap_or(0)
                                } else {
                                    0
                                };
                                self.start(first);
                            }
                        }
                        if let Page::Artist(id) = &page {
                            if outline_button(ui, &format!("{WAVE_SINE}  Волна по артисту"), 148.)
                            {
                                self.open_station(
                                    format!("artist:{id}"),
                                    &self.content.title.clone(),
                                );
                            }
                        }
                        if self.page == page && !self.loading {
                            self.catalog_pin_button(ui);
                        }
                        if page == Page::Liked && pill(ui, "Не нравится", false) {
                            self.open(Page::Disliked, "Не нравится")
                        }
                    });
                    if matches!(page, Page::Artist(_)) && self.page == page && !self.loading {
                        self.artist_actions(ui);
                    }
                });
            });
            ui.add_space(14.);
        } else if page == Page::Home {
            self.home_page(ui);
            return;
        } else if page == Page::Search {
            ui.horizontal(|ui| {
                label(ui, "Поиск", 28., true, ink());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    for (by_line, name) in [(true, "По строке"), (false, "В каталоге")]
                    {
                        if pill(ui, name, self.view.by_line == by_line)
                            && self.view.by_line != by_line
                        {
                            self.view.by_line = by_line;
                            self.query.clear();
                            self.load(Page::Search, "Поиск");
                        }
                    }
                });
            });
            ui.add_space(14.);
        } else if page != Page::Wave {
            label(ui, &self.content.title, 28., true, ink());
            ui.add_space(14.);
        }
        if page != self.page {
            return;
        }
        if page == Page::Queue && self.uid != 0 {
            let has_tracks = self
                .player
                .queue
                .iter()
                .any(|t| !t.id.is_empty() && !t.id.starts_with("local:"));
            let enabled = has_tracks && !self.view.saving_queue && !self.view.creating;
            if ui
                .add_enabled(enabled, Button::new("Сохранить в приватный плейлист"))
                .clicked()
            {
                self.view.queue_playlist_tracks = Some(queue_playlist::entries(&self.player.queue));
                self.view.queue_saved = None;
                self.error.clear();
                self.new_list = format!("Очередь · {}", chrono::Local::now().format("%d.%m.%Y"));
                self.view.create = true;
            }
            if self.view.saving_queue {
                ui.label(RichText::new("Сохранение очереди…").color(ink_dim()));
            } else if let Some(title) = &self.view.queue_saved {
                ui.label(RichText::new(format!("Сохранено в «{title}»")).color(ink_dim()));
            }
            ui.add_space(12.);
        }
        if let Page::Playlist(owner, kind) = page {
            if owner == self.uid
                && self
                    .prefs
                    .pending_queue_playlists
                    .get(&owner)
                    .is_some_and(|pending| pending.contains_key(&kind))
            {
                if ui
                    .add_enabled(
                        !self.view.saving_queue,
                        Button::new("Проверить сохранение очереди"),
                    )
                    .clicked()
                {
                    self.recover_queue_playlist(kind);
                }
                ui.add_space(12.);
            }
        }
        match page {
            Page::Settings | Page::Stats => return,
            Page::Lyrics => return,
            Page::Wave => {
                self.wave_page(ui);
                return;
            }
            Page::Library => {
                self.library_page(ui);
                return;
            }
            Page::ArtistAlbums(_) => {
                self.artist_albums_grid(ui, usize::MAX);
                return;
            }
            Page::Collection => {
                ui.horizontal_wrapped(|ui| {
                    if pill(ui, &format!("{FOLDER_OPEN}  Локальная музыка"), false) {
                        self.open(Page::Local, "Локальная музыка");
                    }
                });
                if self.page != Page::Collection {
                    return;
                }
                heading(ui, "Плейлисты");
                if self.uid > 0 {
                    if pill(ui, "+  Создать плейлист", false) {
                        self.view.queue_playlist_tracks = None;
                        self.view.create = true;
                        self.new_list.clear();
                        self.view.public = false;
                    }
                    ui.add_space(12.);
                }
                self.playlist_cards(ui);
                if !self.content.artists.is_empty() {
                    self.cards(ui, true)
                }
                if !self.content.albums.is_empty() {
                    self.cards(ui, false)
                }
                return;
            }
            Page::Local => {
                ui.horizontal(|ui| {
                    if pill(ui, &format!("{FOLDER_OPEN}   Выбрать папку"), false) {
                        if let Some(path) = rfd::FileDialog::new().pick_folder() {
                            self.scan(path.to_string_lossy().into_owned());
                        }
                    }
                    if !self.prefs.folder.is_empty() {
                        if pill(ui, "Обновить", false) {
                            self.scan(self.prefs.folder.clone())
                        }
                        label(ui, &self.prefs.folder, 12., false, ink_dim());
                    }
                });
                ui.add_space(12.);
            }
            Page::Search => {
                let hint = if self.view.by_line {
                    "Вспомни несколько слов из песни"
                } else {
                    "Треки, артисты, альбомы"
                };
                egui::Frame::new()
                    .fill(surface())
                    .corner_radius(12.)
                    .inner_margin(Margin::symmetric(16, 3))
                    .stroke((1., if self.query.is_empty() { divider() } else { a }))
                    .show(ui, |ui| {
                        ui.allocate_ui_with_layout(
                            vec2(ui.available_width(), 36.),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                label(ui, MAGNIFYING_GLASS, 17., false, a);
                                let submit = ui
                                    .add(
                                        TextEdit::singleline(&mut self.query)
                                            .frame(false)
                                            .vertical_align(Align::Center)
                                            .margin(Margin::symmetric(0, 7))
                                            .hint_text(hint)
                                            .font(font(13., false))
                                            .desired_width((ui.available_width() - 122.).max(60.)),
                                    )
                                    .lost_focus()
                                    && ui.input(|i| i.key_pressed(Key::Enter));
                                if btn(ui, "Найти", 68., 32., surface(), a, 13.).clicked() || submit
                                {
                                    self.open(Page::Search, "Поиск")
                                }
                                if icon(ui, X, "Очистить", ink_dim()) {
                                    self.query.clear();
                                    self.load(Page::Search, "Поиск")
                                }
                            },
                        );
                    });
                ui.add_space(18.);
                if self.loading {
                    self.tracks_skeleton(ui);
                    return;
                }
                if self.view.by_line {
                    label(
                        ui,
                        "Поиск по текстам Genius и NetEase",
                        12.,
                        false,
                        ink_dim(),
                    );
                    let mut next = None;
                    for hit in &self.content.hits {
                        ui.add_space(14.);
                        if ui
                            .add(
                                Label::new(
                                    RichText::new(format!("{}   ·   {}", hit.title, hit.artist))
                                        .font(font(15., true)),
                                )
                                .sense(Sense::click()),
                            )
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .clicked()
                        {
                            next = Some(format!("{} {}", hit.artist, hit.title))
                        }
                        label(
                            ui,
                            format!("{}    ·    {}", hit.fragment, hit.source),
                            13.,
                            false,
                            ink_dim(),
                        );
                        line(ui);
                    }
                    if let Some(q) = next {
                        self.query = q;
                        self.view.by_line = false;
                        self.load(Page::Search, "Поиск");
                    }
                    return;
                }
                ui.horizontal(|ui| {
                    for (i, (title, n)) in [
                        ("Все", 0),
                        ("Треки", self.content.tracks.len()),
                        ("Артисты", self.content.artists.len()),
                        ("Альбомы", self.content.albums.len()),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let name = if i == 0 {
                            title.to_string()
                        } else {
                            format!("{title}   {n}")
                        };
                        let r = ui
                            .add(
                                Label::new(
                                    RichText::new(name)
                                        .font(font(13., self.tab == i))
                                        .color(if self.tab == i { ink() } else { ink_dim() }),
                                )
                                .sense(Sense::click()),
                            )
                            .on_hover_cursor(CursorIcon::PointingHand);
                        if r.clicked() {
                            self.tab = i
                        }
                        if self.tab == i {
                            ui.painter().line_segment(
                                [
                                    r.rect.left_bottom() + vec2(0., 10.),
                                    r.rect.right_bottom() + vec2(0., 10.),
                                ],
                                (2., a),
                            );
                        }
                        ui.add_space(14.);
                    }
                });
                ui.add_space(6.);
                line(ui);
                if self.tab == 0 || self.tab == 1 {
                    heading(ui, "Треки");
                    if self.tab == 0 && self.content.tracks.len() > 5 {
                        self.rows_limited(ui, 5);
                        if ui.link(RichText::new("Все треки").color(a)).clicked() {
                            self.tab = 1;
                        }
                    } else {
                        self.rows(ui)
                    }
                }
                if (self.tab == 0 || self.tab == 2) && !self.content.artists.is_empty() {
                    self.cards(ui, true)
                }
                if (self.tab == 0 || self.tab == 3) && !self.content.albums.is_empty() {
                    self.cards(ui, false)
                }
                return;
            }
            _ => {}
        }
        if page != self.page {
            return;
        }
        if let Page::Artist(id) = &page {
            if !self.content.tracks.is_empty() {
                ui.horizontal(|ui| {
                    label(ui, "Популярные треки", 20., true, ink());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if super::shelves::home_link(ui, "Все треки", Some("Все треки артиста"))
                        {
                            let title = format!("{} · Все треки", self.content.title);
                            self.open(Page::ArtistTracks(id.clone()), &title);
                        }
                    });
                });
                if self.page == page {
                    self.rows_limited(ui, 5);
                }
            }
            if self.page == page && !self.content.albums.is_empty() {
                ui.add_space(20.);
                ui.horizontal(|ui| {
                    label(ui, "Альбомы", 20., true, ink());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if super::shelves::home_link(ui, "Все альбомы", Some("Все альбомы артиста"))
                        {
                            let title = format!("{} · Все альбомы", self.content.title);
                            self.open(Page::ArtistAlbums(id.clone()), &title);
                        }
                    });
                });
                if self.page == page {
                    ui.add_space(8.);
                    self.artist_albums_grid(ui, 5);
                }
            }
            return;
        }
        if !matches!(page, Page::Wave | Page::Queue) {
            let refresh_pins = page == Page::Pinned && self.prefs.sync_pins;
            let refresh_catalog = matches!(page, Page::Playlist(..) | Page::ArtistTracks(_));
            let busy_playlist = match page {
                Page::Playlist(owner, kind) => self.view.playlist_edits.contains(&(owner, kind)),
                _ => false,
            };
            let hint = if matches!(page, Page::Playlist(..)) {
                "\u{e001} Найти в плейлисте"
            } else {
                "\u{e001} Поиск по трекам"
            };
            if refresh_catalog || refresh_pins {
                let busy = self.loading
                    || self.view.refreshing_catalog
                    || busy_playlist
                    || (refresh_pins && self.view.track_pins.loading);
                if search_and_refresh(ui, &mut self.filter, hint, busy, false) {
                    if refresh_pins {
                        self.request_track_pins(None);
                    } else {
                        let title = self.content.title.clone();
                        let filter = self.filter.clone();
                        self.load(page.clone(), &title);
                        self.filter = filter;
                    }
                }
            } else {
                field(
                    ui,
                    &mut self.filter,
                    hint,
                    ui.available_width().min(244.),
                    false,
                );
            }
            if page == Page::Pinned {
                if let Some(error) = &self.view.track_pins.error {
                    ui.add(Label::new(RichText::new(error).color(Color32::LIGHT_RED)).wrap());
                }
            }
            ui.add_space(12.);
        }

        self.rows(ui);
    }
}

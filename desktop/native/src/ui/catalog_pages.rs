mod search;
mod discovery;
mod mixes;

use super::*;

fn header_actions(ui: &mut Ui, buttons: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 33.),
        Layout::left_to_right(Align::Center).with_main_wrap(true),
        |ui| {
            ui.spacing_mut().item_spacing = vec2(6., 6.);
            ui.spacing_mut().interact_size.y = 33.;
            buttons(ui);
        },
    );
}

#[test]
fn artist_play_and_secondary_controls_share_a_row() {
    egui::__run_test_ui(|ui| {
        header_actions(ui, |ui| {
            let play = ui.add_enabled_ui(true, |ui| {
                ui.allocate_exact_size(vec2(112., 33.), Sense::click()).0
            }).inner;
            let wave = ui.allocate_exact_size(vec2(119., 33.), Sense::click()).0;
            let more = ui.allocate_exact_size(vec2(33., 33.), Sense::click()).0;
            assert_eq!(play.top(), wave.top());
            assert_eq!(wave.top(), more.top());
        });
    });
}

impl App {
    pub(super) fn content(&mut self, ui: &mut Ui) {
        if self.page == Page::Stats {
            self.statistics(ui);
            return;
        }
        let page = self.page.clone();
        let a = self.accent();
        if let Page::Mix(target) = page {
            self.mix_page(ui, target);
            return;
        }
        if self.loading && !matches!(page, Page::Search | Page::Library) {
            self.page_skeleton(ui);
            return;
        }
        if self.page_failed() {
            self.failed_page(ui);
            return;
        }
        if matches!(
            page,
            Page::Playlist(..) | Page::Album(_) | Page::Liked | Page::Disliked | Page::Artist(_)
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
                            Page::Liked | Page::Disliked => "Коллекция",
                            _ => "Плейлист",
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
                    header_actions(ui, |ui| {
                        let pending = matches!(&page, Page::Artist(id)
                            if self.view.artist_play_pending.as_ref().is_some_and(|(loading, _)| id == loading));
                        let play_label = if pending { "Загружаем…".to_owned() } else { format!("{PLAY_FILL}  Слушать") };
                        let playable = !pending && (page != Page::Liked || !self.content.tracks.is_empty());
                        let play = ui.add_enabled_ui(playable, |ui| {
                            btn(ui, &play_label,
                                112., 33., a, accent_text(a), 13.).clicked()
                        }).inner;
                        let shuffle = !matches!(page, Page::Artist(_)) && !self.content.tracks.is_empty()
                            && ui.add_enabled_ui(playable, |ui| {
                                outline_button(ui, &format!("{SHUFFLE}  Перемешать"), 126.)
                            }).inner;
                        if play || shuffle {
                            if let Page::Artist(id) = &page {
                                self.play_artist(id, shuffle);
                            } else if page == Page::Liked {
                                let rows = self.liked_rows();
                                if rows.is_empty() { return; }
                                self.player.shuffle = shuffle;
                                let first = if shuffle { rand::random::<usize>() % rows.len() } else { 0 };
                                self.play_library_results(&rows, first);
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
                        if let Page::Playlist(owner, kind) = &page {
                            if *owner == self.uid && *owner > 0 && *kind > 0 &&
                                outline_button(ui, "Загрузить трек", 134.) {
                                self.pick_playlist_upload(*kind);
                            }
                        }
                        if let Page::Artist(id) = &page {
                            if artist_wave_button(ui, id) {
                                self.open_station(format!("artist:{id}"), &self.content.title.clone());
                            }
                        }
                        if self.page == page && !self.loading {
                            self.catalog_action_buttons(ui, &page);
                            if let Page::Artist(id) = &page {
                                self.artist_heart(ui, id);
                            }
                            if self.page == page && !matches!(page, Page::Artist(_)) {
                                self.catalog_pin_button(ui);
                            }
                            self.catalog_menu_button(ui, &page);
                        }
                        if matches!(page, Page::Liked | Page::Disliked) {
                            if tool_button(ui, if page == Page::Liked { HEART_FILL } else { HEART }, "Мне нравится", if page == Page::Liked { a } else { ink_dim() }) && page != Page::Liked {
                                self.open(Page::Liked, "Мне нравится");
                            }
                            if tool_button(ui, THUMBS_DOWN, "Не нравится", if page == Page::Disliked { a } else { ink_dim() }) && page != Page::Disliked {
                                self.open(Page::Disliked, "Не нравится");
                            }
                        }
                    });
                    if matches!(page, Page::Artist(_)) && self.page == page && !self.loading {
                        ui.add_space(8.);
                        if ui.link(RichText::new("Подробнее").font(font(13., false))).clicked() {
                            self.view.artist_details_open = true;
                        }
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
                    if self.uid > 0 && pill(ui, &format!("{DOWNLOAD_SIMPLE}  Экспорт коллекции"), false) {
                        self.view.export_open = true;
                    }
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
                self.playlist_cards(ui, false);
                if !self.content.artists.is_empty() {
                    self.cards(ui, true)
                }
                if !self.content.albums.is_empty() {
                    self.cards(ui, false)
                }
                if !self.playlist_indices(true).is_empty() {
                    ui.add_space(16.);
                    heading(ui, "Скрытые плейлисты");
                    self.playlist_cards(ui, true);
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
                self.search_results_page(ui, a);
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
        if page == Page::Liked {
            self.liked_filters(ui);
            return;
        }
        if page != Page::Wave {
            let refresh_pins = page == Page::Pinned && self.prefs.sync_pins;
            let refresh_catalog = matches!(page, Page::Playlist(..) | Page::ArtistTracks(_));
            let busy_playlist = match page {
                Page::Playlist(owner, kind) => self.view.playlist_edits.contains(&(owner, kind)),
                _ => false,
            };
            let hint = if page == Page::Queue {
                "\u{e001} Найти в очереди"
            } else if matches!(page, Page::Playlist(..)) {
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
                        self.request_track_pins();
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
                    ui.add(Label::new(RichText::new(error).color(danger())).wrap());
                }
            }
            ui.add_space(12.);
        }

        self.rows(ui);
    }
}

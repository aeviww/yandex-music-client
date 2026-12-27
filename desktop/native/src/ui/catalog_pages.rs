use super::*;

impl App {
    pub(super) fn content(&mut self, ui: &mut Ui) {
        if self.page == Page::Stats {
            self.statistics(ui);
            return;
        }
        let page = self.page.clone();
        let a = self.accent();
        if self.loading {
            ui.spinner();
        }
        if !self.error.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(Color32::LIGHT_RED, &self.error);
                if icon(ui, X, "Скрыть", DIM) {
                    self.error.clear()
                }
            });
        }
        if matches!(
            page,
            Page::Playlist(..) | Page::Album(_) | Page::Liked | Page::Artist(_) | Page::Track(_)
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
                self.cover(ui, url.as_deref(), side, false);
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
                            Page::Album(_) => "АЛЬБОМ",
                            Page::Artist(_) => artist_caption.as_str(),
                            Page::Track(_) => "ТРЕК",
                            Page::Liked => "КОЛЛЕКЦИЯ",
                            _ => "ПЛЕЙЛИСТ",
                        },
                        11.,
                        false,
                        DIM,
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
                        WHITE,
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
                        if matches!(page, Page::Artist(_) | Page::Track(_)) {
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
                        DIM,
                    );
                    ui.add_space(14.);
                    ui.horizontal(|ui| {
                        if btn(
                            ui,
                            &format!("{PLAY_FILL}  Слушать"),
                            112.,
                            33.,
                            a,
                            accent_text(a),
                            13.,
                        )
                        .clicked()
                        {
                            self.player.shuffle = false;
                            self.start(0)
                        }
                        if !matches!(page, Page::Track(_))
                            && !self.content.tracks.is_empty()
                            && outline_button(ui, &format!("{SHUFFLE}  Перемешать"), 126.)
                        {
                            self.player.shuffle = true;
                            self.start(rand::random::<usize>() % self.content.tracks.len())
                        }
                        if page == Page::Liked && pill(ui, "Не нравится", false) {
                            self.open(Page::Disliked, "Не нравится")
                        }
                    });
                });
            });
            ui.add_space(14.);
            if matches!(page, Page::Track(_)) {
                if let Some(t) = self.content.tracks.first().cloned() {
                    ui.horizontal(|ui| {
                        label(ui, "Артист", 13., false, DIM);
                        for ar in &t.artists {
                            if ui
                                .add(
                                    Label::new(RichText::new(&ar.name).color(a))
                                        .sense(Sense::click()),
                                )
                                .clicked()
                            {
                                self.open(Page::Artist(ar.id.clone()), &ar.name);
                            }
                        }
                        label(ui, clock(t.duration_ms.unwrap_or(0)), 13., false, DIM);
                    });
                }
                return;
            }
        } else if page == Page::Home {
            use chrono::Timelike;
            let greeting = match chrono::Local::now().hour() {
                0..=5 => "доброй ночи",
                6..=11 => "доброе утро",
                12..=17 => "добрый день",
                _ => "добрый вечер",
            };
            ui.horizontal(|ui| {
                label(ui, greeting, 28., true, WHITE);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if pill(ui, "Настроить", false) {
                        self.open(Page::Settings, "Настройки")
                    }
                    if pill(ui, "Поиск", false) {
                        self.open(Page::Search, "Поиск")
                    }
                    if pill(ui, "Коллекция", false) {
                        self.open(Page::Collection, "Коллекция")
                    }
                });
            });
            ui.add_space(12.);
        } else if page == Page::Search {
            ui.horizontal(|ui| {
                label(ui, "Поиск", 28., true, WHITE);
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
            label(ui, &self.content.title, 28., true, WHITE);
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
                ui.label(RichText::new("Сохранение очереди…").color(DIM));
            } else if let Some(title) = &self.view.queue_saved {
                ui.label(RichText::new(format!("Сохранено в «{title}»")).color(DIM));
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
            Page::Home => {
                if self.current().is_some() {
                    if ui.available_width() >= 620. {
                        ui.columns(2, |columns| {
                            self.resume_card(&mut columns[0]);
                            self.wave(&mut columns[1]);
                        });
                    } else {
                        self.resume_card(ui);
                        ui.add_space(12.);
                        self.wave(ui);
                    }
                } else {
                    self.wave(ui)
                }
                ui.add_space(12.);
                line(ui);
                if !self.playlists.is_empty() {
                    ui.add_space(19.);
                    self.compact_playlists(ui);
                }
                let mut seen = HashSet::new();
                let recent: Vec<_> = self
                    .prefs
                    .stats
                    .iter()
                    .enumerate()
                    .rev()
                    .filter(|(_, e)| e.seconds >= 20. && seen.insert(&e.id))
                    .take(5)
                    .map(|(i, _)| i)
                    .collect();
                if !recent.is_empty() {
                    heading(ui, "Недавно слушали");
                    for (k, i) in recent.into_iter().enumerate() {
                        self.stat_row(ui, i, &(k + 1).to_string(), None);
                    }
                }
                if !self.content.albums.is_empty() {
                    self.cards(ui, false)
                }
                ui.add_space(18.);
                self.neuro_cards(ui);
                ui.add_space(18.);
                return;
            }
            Page::Wave => {
                self.wave_page(ui);
                return;
            }
            Page::Collection => {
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
                        label(ui, &self.prefs.folder, 12., false, DIM);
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
                    .fill(SURFACE)
                    .corner_radius(12.)
                    .inner_margin(Margin::symmetric(16, 3))
                    .stroke((1., if self.query.is_empty() { LINE } else { a }))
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
                                if btn(ui, "Найти", 68., 32., SURFACE, a, 13.).clicked() || submit
                                {
                                    self.open(Page::Search, "Поиск")
                                }
                                if icon(ui, X, "Очистить", DIM) {
                                    self.query.clear();
                                    self.load(Page::Search, "Поиск")
                                }
                            },
                        );
                    });
                ui.add_space(18.);
                if self.view.by_line {
                    label(ui, "Поиск по текстам Genius и NetEase", 12., false, DIM);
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
                            DIM,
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
                                        .color(if self.tab == i { WHITE } else { DIM }),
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
        if matches!(page, Page::Artist(_)) {
            ui.horizontal(|ui| {
                for (id, title) in ["Треки", "Альбомы", "Об артисте"].iter().enumerate()
                {
                    if (id == 1 && self.content.albums.is_empty())
                        || (id == 2 && self.content.bio.is_empty())
                    {
                        continue;
                    }
                    if pill(ui, title, self.tab == id) {
                        self.tab = id;
                    }
                }
            });
            if self.tab == 1 {
                self.cards(ui, false);
                return;
            }
            if self.tab == 2 {
                ui.add_space(18.);
                ui.add(Label::new(RichText::new(&self.content.bio).size(14.)).wrap());
                return;
            }
            ui.add_space(12.);
        }
        if !matches!(page, Page::Wave | Page::Queue) {
            ui.horizontal(|ui| {
                let refresh_pins = page == Page::Pinned && self.prefs.sync_pins;
                let reserved = if refresh_pins { 84. } else { 0. };
                field(
                    ui,
                    &mut self.filter,
                    if matches!(page, Page::Playlist(..)) {
                        "\u{e001} Найти в плейлисте"
                    } else {
                        "\u{e001} Поиск по трекам"
                    },
                    (ui.available_width() - reserved).clamp(1., 244.),
                    false,
                );
                if refresh_pins
                    && ui
                        .add_enabled(!self.view.track_pins.loading, Button::new("Обновить"))
                        .clicked()
                {
                    self.request_track_pins(None);
                }
            });
            if page == Page::Pinned {
                if let Some(error) = &self.view.track_pins.error {
                    ui.add(Label::new(RichText::new(error).color(Color32::LIGHT_RED)).wrap());
                }
            }
            ui.add_space(12.);
        }

        self.rows(ui);
        if matches!(page, Page::Artist(_)) && !self.content.albums.is_empty() {
            self.cards(ui, false);
        }
    }
}

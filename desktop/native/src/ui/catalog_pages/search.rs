use super::*;

impl App {
    pub(super) fn search_results_page(&mut self, ui: &mut Ui, a: Color32) {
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
                ("Плейлисты", self.content.search_playlists.len()),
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
        let order = match self.tab {
            1 => vec![SearchCategory::Tracks],
            2 => vec![SearchCategory::Artists],
            3 => vec![SearchCategory::Albums],
            4 => vec![SearchCategory::Playlists],
            _ if self.content.search_order.is_empty() => vec![SearchCategory::Tracks, SearchCategory::Artists, SearchCategory::Albums, SearchCategory::Playlists],
            _ => self.content.search_order.clone(),
        };
        for category in order {
            if self.page != Page::Search { break; }
            match category {
                SearchCategory::Tracks => if !self.content.tracks.is_empty() {
                    heading(ui, "Треки");
                    if self.tab == 0 && self.content.tracks.len() > 5 {
                        self.rows_limited(ui, 5);
                        if ui.link(RichText::new("Все треки").color(a)).clicked() { self.tab = 1; }
                    } else { self.rows(ui); }
                },
                SearchCategory::Artists => if !self.content.artists.is_empty() { self.cards(ui, true); },
                SearchCategory::Albums => if !self.content.albums.is_empty() { self.cards(ui, false); },
                SearchCategory::Playlists => if !self.content.search_playlists.is_empty() {
                    heading(ui, "Плейлисты");
                    let playlists = self.content.search_playlists.clone();
                    let mut open = None;
                    ScrollArea::horizontal().id_salt("search-playlists").show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for playlist in playlists {
                                ui.allocate_ui_with_layout(vec2(142., 190.), Layout::top_down(Align::Min), |ui| {
                                    if self.cover(ui, playlist.cover_url.as_deref(), 142., false).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                        if let Some(owner) = playlist.owner_uid { open = Some((owner, playlist.kind, playlist.title.clone())); }
                                    }
                                    label(ui, &playlist.title, 13., true, ink());
                                    label(ui, format!("{} треков", playlist.track_count), 12., false, ink_dim());
                                });
                                ui.add_space(8.);
                            }
                        });
                    });
                    if let Some((owner, kind, title)) = open { self.open(Page::Playlist(owner, kind), &title); }
                },
            }
        }
        return;
    }
}

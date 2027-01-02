use super::*;

impl App {
    pub(super) fn search_results_page(&mut self, ui: &mut Ui, a: Color32) {
        let hint = if self.view.by_line {
            "Вспомни несколько слов из песни"
        } else {
            "Треки, артисты, альбомы"
        };
        let mut find_x = ui.max_rect().right() - 96.;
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
                        let find = btn(ui, "Найти", 68., 32., surface(), a, 13.);
                        find_x = find.rect.center().x;
                        if find.clicked() || submit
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
        if !self.view.by_line {
            if self.query.trim().is_empty() {
                self.music_mixes(ui);
            } else {
                self.genre_picker(ui);
            }
            if self.page != Page::Search { return; }
        }
        if self.query.trim().is_empty() {
            let history = self.prefs.search_history.get(&self.uid).cloned().unwrap_or_default();
            if history.iter().any(|(mode, _)| *mode == self.view.by_line) {
                ui.horizontal(|ui| {
                    label(ui, "История поиска", 16., true, ink());
                    let width = ui.painter().layout_no_wrap("Очистить историю".into(), font(13., true), ink()).size().x + 26.;
                    ui.add_space((find_x - width * 0.5 - ui.next_widget_position().x).max(0.));
                    if pill(ui, "Очистить историю", false) {
                        let mode = self.view.by_line;
                        self.prefs.search_history.entry(self.uid).or_default().retain(|(m, _)| *m != mode);
                        self.save_prefs();
                    }
                });
                for (index, (mode, query)) in history.into_iter().enumerate() {
                    if mode != self.view.by_line { continue; }
                    let mut remove = false;
                    ui.horizontal(|ui| {
                        remove = icon(ui, X, "Удалить запрос", ink_dim());
                        let width = ui.available_width().min(300.).max(1.);
                        let (rect, hit) = ui.allocate_exact_size(vec2(width, 28.), Sense::click());
                        let hit = hit.on_hover_cursor(CursorIcon::PointingHand);
                        hit.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &query));
                        if hit.hovered() || hit.has_focus() {
                            ui.painter().rect_filled(rect, 14., surface_hover());
                        }
                        let mut job = egui::text::LayoutJob::simple_singleline(
                            query.clone(), font(13., false), ink(),
                        );
                        job.wrap.max_width = (rect.width() - 20.).max(1.);
                        job.wrap.max_rows = 1;
                        job.wrap.break_anywhere = true;
                        let galley = ui.painter().layout_job(job);
                        let text_pos = pos2(rect.left() + 10., rect.center().y - galley.size().y / 2.);
                        let truncated = galley.elided;
                        ui.painter().with_clip_rect(rect).galley(text_pos, galley, ink());
                        let hit = if truncated { hit.on_hover_text(&query) } else { hit };
                        if hit.clicked() {
                            self.query = query;
                            self.open(Page::Search, "Поиск");
                        }
                    });
                    if remove {
                        self.prefs.search_history.entry(self.uid).or_default().remove(index);
                        self.save_prefs();
                        break;
                    }
                }
            }
            return;
        }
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
        if self.page == Page::Search && self.tab == 1 && self.content.next_tracks.is_some() {
            if self.content.fetching_tracks { ui.spinner(); }
            else if pill(ui, "Ещё треки", false) { self.more_tracks(); }
        }
    }

    fn more_tracks(&mut self) {
        let Some(page)=self.content.next_tracks else{return};
        let query = self.content.search_query.clone();
        let rev=self.rev;
        let api=self.api.clone();
        self.content.fetching_tracks=true;
        self.task(async move{api.search_tracks_page(&query,page).await},move |a,result|{
            if a.rev!=rev || a.page!=Page::Search{return}
            a.content.fetching_tracks=false;
            match result{
                Ok((tracks,more))=>{
                    let mut seen:HashSet<_>=a.content.tracks.iter().map(|t|t.id.clone()).collect();
                    a.content.tracks.extend(tracks.into_iter().filter(|t|seen.insert(t.id.clone())));
                    a.content.next_tracks=more.then_some(page+1);
                }
                Err(e)=>a.error=e,
            }
        });
    }
}

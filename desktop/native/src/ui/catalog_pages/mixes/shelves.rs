use super::*;
use crate::ui::pins::SidebarPin;

impl App {
    pub(in crate::ui::catalog_pages) fn mix_page(&mut self, ui: &mut Ui, target: MixTarget) {
        let page = self.page.clone();
        label(ui, &self.content.title, 32., true, ink());
        ui.add_space(12.);
        if matches!(target, MixTarget::Genres | MixTarget::AllGenres) {
            let all = target == MixTarget::AllGenres;
            ui.horizontal(|ui| {
                if pill(ui, "Популярные", !all) && all {
                    self.load(Page::Mix(MixTarget::Genres), "Жанры")
                }
                if pill(ui, "Все жанры", all) && !all {
                    self.load(Page::Mix(MixTarget::AllGenres), "Жанры")
                }
            });
            if page != self.page {
                return;
            }
            ui.add_space(16.);
            if all {
                self.all_genres(ui);
                return;
            }
            self.genre_waves(ui);
        } else if let MixTarget::Genre(tag) = &target {
            if let Some(genre) = self
                .view
                .genre_catalog
                .iter()
                .find(|g| g.seed.strip_prefix("genre:") == Some(tag))
                .cloned()
            {
                ui.horizontal(|ui| {
                    if pill(ui, &format!("{PLAY_FILL}  Моя волна по жанру"), true) {
                        self.open_station(genre.seed.clone(), &genre.title)
                    }
                    self.genre_pin(ui, &genre);
                });
                ui.add_space(12.);
            }
        }
        if self.page != page {
            return;
        }
        if self.loading {
            ui.spinner();
            return;
        }
        if !self.error.is_empty() {
            label(ui, &self.error, 13., false, ink_dim());
            if pill(ui, "Повторить", false) {
                self.load(page, &self.content.title.clone())
            }
            return;
        }
        let detail = matches!(target, MixTarget::Meta(_) | MixTarget::Tag(_));
        for i in 0..self.content.mix_sections.len() {
            let row = self.content.mix_sections[i].clone();
            ui.push_id(i, |ui| {
                if !row.title.is_empty() {
                    let caption = RichText::new(format!("{}  {CARET_RIGHT}", row.title))
                        .font(font(20., true))
                        .color(ink());
                    if ui
                        .add(Label::new(caption).sense(Sense::click()))
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.open(Page::Mix(row.target.clone()), &row.title);
                        return;
                    }
                    ui.add_space(10.);
                }
                self.mix_row(ui, row.target, detail);
                ui.add_space(23.);
            });
            if self.page != page {
                return;
            }
        }
    }

    fn genre_pin(&mut self, ui: &mut Ui, g: &Genre) {
        let pin = SidebarPin::genre(g);
        let on = self.has_sidebar_pin(&pin);
        if icon(
            ui,
            if on { PUSH_PIN_SLASH } else { PUSH_PIN },
            if on {
                "Открепить"
            } else {
                "Закрепить"
            },
            if on { self.accent() } else { ink_dim() },
        ) {
            self.toggle_sidebar_pin(pin)
        }
    }

    fn all_genres(&mut self, ui: &mut Ui) {
        if self.view.genres_loading {
            ui.spinner();
            return;
        }
        if self.view.genre_catalog.is_empty() {
            if pill(ui, "Загрузить жанры", false) {
                self.request_genres()
            }
            return;
        }
        let mut genres: Vec<_> = self
            .view
            .genre_catalog
            .iter()
            .filter(|g| {
                !g.subgenre
                    && !matches!(
                        g.seed.as_str(),
                        "genre:fiction"
                            | "genre:nonfictionliterature"
                            | "genre:booksnotinrussian"
                            | "genre:audiobooks"
                            | "genre:fairytales"
                            | "genre:poemsforchildren"
                            | "genre:children"
                            | "genre:forchildren"
                            | "genre:other"
                            | "genre:podcasts"
                    )
            })
            .cloned()
            .collect();
        genres.sort_by_cached_key(|g| {
            let key = g.title.to_lowercase().replace('ё', "е");
            (key.starts_with(|c: char| c.is_ascii_alphabetic()), key)
        });
        for g in genres {
            let (r, res) = ui.allocate_exact_size(vec2(ui.available_width(), 48.), Sense::click());
            if res.hovered() {
                ui.painter().rect_filled(r, 8., surface_hover());
            }
            ui.painter().text(
                r.left_center() + vec2(8., 0.),
                Align2::LEFT_CENTER,
                &g.title,
                font(16., true),
                ink(),
            );
            ui.painter().text(
                r.right_center() - vec2(12., 0.),
                Align2::RIGHT_CENTER,
                CARET_RIGHT,
                font(16., true),
                ink_dim(),
            );
            res.context_menu(|ui| self.sidebar_pin_menu(ui, SidebarPin::genre(&g)));
            if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                self.open(
                    Page::Mix(MixTarget::Genre(g.seed.trim_start_matches("genre:").into())),
                    &g.title,
                );
                return;
            }
        }
    }

    fn genre_waves(&mut self, ui: &mut Ui) {
        let genres: Vec<_> = self
            .view
            .genre_catalog
            .iter()
            .filter(|g| g.subgenre)
            .take(16)
            .cloned()
            .collect();
        if genres.is_empty() {
            return;
        }
        label(ui, "Эти жанры стоит услышать", 20., true, ink());
        label(ui, "Какой выберете вы?", 14., false, ink_dim());
        ui.add_space(8.);
        let w = ui.available_width().min(288.);
        ScrollArea::horizontal()
            .id_salt("genre-waves")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (i, g) in genres.iter().enumerate() {
                        let (r, res) = ui.allocate_exact_size(vec2(w, 72.), Sense::click());
                        if !ui.is_rect_visible(r) {
                            continue;
                        }
                        let color = [
                            Color32::from_rgb(180, 12, 95),
                            Color32::from_rgb(74, 49, 185),
                            Color32::from_rgb(15, 107, 117),
                            Color32::from_rgb(160, 63, 29),
                        ][i % 4];
                        let p = ui.painter_at(r.shrink2(vec2(0., 1.)));
                        p.rect_filled(r, 14., color);
                        for n in 0..18 {
                            let points = (0..=50)
                                .map(|k| {
                                    let t = k as f32 / 50.;
                                    pos2(
                                        r.left() + t * w,
                                        r.top()
                                            + 52.
                                            + (t * 7. + i as f32 + n as f32 * 0.05).sin() * 8.
                                            + n as f32,
                                    )
                                })
                                .collect();
                            p.add(Shape::line(
                                points,
                                Stroke::new(1.7_f32, Color32::from_white_alpha(3 + n / 2)),
                            ));
                        }
                        p.text(
                            r.center() - vec2(0., 13.),
                            Align2::CENTER_CENTER,
                            "Моя волна по жанру",
                            font(12., true),
                            Color32::WHITE,
                        );
                        let text = RichText::new(format!("{PLAY_FILL}  {}", g.title))
                            .font(font(17., true))
                            .color(Color32::WHITE);
                        let galley = WidgetText::from(text).into_galley(
                            ui,
                            Some(TextWrapMode::Truncate),
                            w - 20.,
                            FontSelection::Default,
                        );
                        p.galley(
                            r.center() + vec2(-galley.size().x / 2., 0.),
                            galley,
                            Color32::WHITE,
                        );
                        res.context_menu(|ui| self.sidebar_pin_menu(ui, SidebarPin::genre(g)));
                        if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                            self.open_station(g.seed.clone(), &g.title);
                            break;
                        }
                    }
                });
            });
        ui.add_space(19.);
    }

    fn mix_row(&mut self, ui: &mut Ui, target: MixTarget, detail: bool) {
        let width = ui.available_width();
        let cols = ((width + 16.) / 168.).floor().max(2.) as usize;
        let side = ((width + 16.) / cols as f32 - 16.).min(195.);
        let height = side + 66.;
        let key = (self.uid, target.clone());
        let Some(result) = self.view.mix_rows.get(&key).cloned() else {
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            if ui.clip_rect().expand(350.).intersects(rect)
                && self.view.mix_loading.len() < 4
                && self.view.mix_loading.insert(key.clone())
            {
                let api = self.api.clone();
                let auth = self.auth_rev;
                self.task(
                    async move { api.mix_playlists(target).await },
                    move |a, result| {
                        a.view.mix_loading.remove(&key);
                        if a.auth_rev == auth {
                            a.view.mix_rows.insert(key, result.map(Arc::new));
                        }
                    },
                );
            }
            for i in 0..cols {
                let r = Rect::from_min_size(
                    rect.min + vec2(i as f32 * (side + 16.), 0.),
                    Vec2::splat(side),
                );
                ui.painter()
                    .rect_filled(r, studio::corners().covers, surface());
            }
            return;
        };
        match result {
            Err(e) => {
                ui.horizontal(|ui| {
                    label(ui, e, 13., false, ink_dim());
                    if pill(ui, "Повторить", false) {
                        self.view.mix_rows.remove(&key);
                    }
                });
            }
            Ok(items) if items.is_empty() => {
                label(ui, "Плейлистов пока нет", 13., false, ink_dim())
            }
            Ok(items) => {
                let mut cards = |ui: &mut Ui, items: &[MixPlaylist]| {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 16.;
                        for item in items {
                            let p = &item.playlist;
                            let (r, res) =
                                ui.allocate_exact_size(vec2(side, height), Sense::click());
                            if !ui.is_rect_visible(r) {
                                continue;
                            }
                            let cover = Rect::from_min_size(r.min, Vec2::splat(side));
                            let paint = ui.painter();
                            let texture = p
                                .cover_url
                                .as_deref()
                                .filter(|_| self.prefs.show_covers)
                                .and_then(|u| self.art(u));
                            if let Some(id) = texture {
                                Image::new((id, cover.size()))
                                    .corner_radius(studio::corners().covers)
                                    .paint_at(ui, cover);
                            } else {
                                paint.rect_filled(cover, studio::corners().covers, surface());
                                paint.text(
                                    cover.center(),
                                    Align2::CENTER_CENTER,
                                    PLAYLIST,
                                    font(32., true),
                                    ink_dim(),
                                );
                            }
                            let fg = if res.hovered() { self.accent() } else { ink() };
                            let mut job = egui::text::LayoutJob::simple(
                                p.title.clone(),
                                font(14., true),
                                fg,
                                side,
                            );
                            job.wrap.max_rows = 2;
                            let name = paint.layout_job(job);
                            let count_y = 12. + name.size().y;
                            paint.galley(cover.left_bottom() + vec2(0., 8.), name, fg);
                            let count = item
                                .likes
                                .map(|v| format!("{HEART}  {}", likes_label(v)))
                                .unwrap_or_else(|| format!("{} треков", p.track_count));
                            paint.text(
                                cover.left_bottom() + vec2(0., count_y),
                                Align2::LEFT_TOP,
                                count,
                                font(13., false),
                                ink_dim(),
                            );
                            if let Some(owner) = p.owner_uid {
                                res.context_menu(|ui| {
                                    self.sidebar_pin_menu(
                                        ui,
                                        SidebarPin::playlist(
                                            owner,
                                            p.kind,
                                            &p.title,
                                            p.cover_url.as_deref(),
                                        ),
                                    )
                                });
                                if res
                                    .on_hover_cursor(CursorIcon::PointingHand)
                                    .on_hover_text(&p.title)
                                    .clicked()
                                {
                                    self.open(Page::Playlist(owner, p.kind), &p.title);
                                    break;
                                }
                            }
                        }
                    });
                };
                if detail {
                    for chunk in items.chunks(cols) {
                        cards(ui, chunk)
                    }
                } else {
                    ScrollArea::horizontal()
                        .id_salt(&key)
                        .show(ui, |ui| cards(ui, &items));
                }
            }
        }
    }
}

fn likes_label(count: u64) -> String {
    let mut label = String::new();
    let digits = count.to_string();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            label.push(' ');
        }
        label.push(c);
    }
    label
}

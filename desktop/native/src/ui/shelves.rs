use super::*;

impl App {
    pub(super) fn compact_playlists(&mut self, ui: &mut Ui) {
        let available = ui.available_width();
        let columns = ((available + 14.) / 208.).floor().max(1.) as usize;
        let count = columns * 2;
        let pages = self.playlists.len().div_ceil(count).max(1);
        let id = ui.id().with("home-playlist-page");
        let mut page = ui
            .data_mut(|data| data.get_temp::<usize>(id).unwrap_or_default())
            .min(pages - 1);
        ui.horizontal(|ui| {
            label(ui, "Плейлисты", 18., true, WHITE);
            if outline_button(ui, "Все", 44.) {
                self.open(Page::Collection, "Коллекция");
            }
            if pages > 1 {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add_enabled(page + 1 < pages, Button::new("›"))
                        .on_hover_text("Следующие плейлисты")
                        .clicked()
                    {
                        page += 1;
                    }
                    if ui
                        .add_enabled(page > 0, Button::new("‹"))
                        .on_hover_text("Предыдущие плейлисты")
                        .clicked()
                    {
                        page -= 1;
                    }
                    label(ui, format!("{} / {pages}", page + 1), 11., false, MUTED);
                });
            }
        });
        ui.data_mut(|data| data.insert_temp(id, page));
        ui.add_space(8.);
        let width = (available - 14. * (columns - 1) as f32) / columns as f32;
        let start = page * count;
        let visible = self.playlists[start..(start + count).min(self.playlists.len())].to_vec();
        for row in visible.chunks(columns) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.;
                for playlist in row {
                    let owner = playlist.owner_uid.unwrap_or(self.uid);
                    let (r, response) = ui.allocate_exact_size(vec2(width, 59.), Sense::click());
                    let response = response
                        .on_hover_text(&playlist.title)
                        .on_hover_cursor(CursorIcon::PointingHand);
                    let art =
                        Rect::from_center_size(r.left_center() + vec2(29., 0.), Vec2::splat(50.));
                    if response.hovered() || response.has_focus() {
                        ui.painter().rect_filled(r, ART_RADIUS, SURFACE);
                    }
                    ui.painter().rect_filled(art, ART_RADIUS, ACTIVE);
                    if let Some(texture) =
                        playlist.cover_url.as_deref().and_then(|url| self.art(url))
                    {
                        Image::new((texture, art.size()))
                            .corner_radius(ART_RADIUS)
                            .paint_at(ui, art);
                    } else {
                        ui.painter().text(
                            art.center(),
                            Align2::CENTER_CENTER,
                            QUEUE,
                            font(21., false),
                            DIM,
                        );
                    }
                    if response.hovered() {
                        ui.painter()
                            .rect_filled(art, ART_RADIUS, Color32::from_black_alpha(120));
                        ui.painter().text(
                            art.center(),
                            Align2::CENTER_CENTER,
                            PLAY_FILL,
                            font(17., false),
                            WHITE,
                        );
                    }
                    let clip =
                        Rect::from_min_max(pos2(art.right() + 10., r.top()), r.max - vec2(5., 0.));
                    let painter = ui.painter().with_clip_rect(clip);
                    painter.text(
                        pos2(clip.left(), r.center().y - 8.),
                        Align2::LEFT_CENTER,
                        &playlist.title,
                        font(13., true),
                        WHITE,
                    );
                    painter.text(
                        pos2(clip.left(), r.center().y + 9.),
                        Align2::LEFT_CENTER,
                        format!("Треков {}", playlist.track_count),
                        font(12., false),
                        DIM,
                    );
                    if response.clicked() {
                        if response
                            .interact_pointer_pos()
                            .is_some_and(|point| art.contains(point))
                        {
                            self.play_playlist(owner, playlist.kind);
                        } else {
                            self.open(Page::Playlist(owner, playlist.kind), &playlist.title);
                        }
                    }
                }
            });
        }
    }

    pub(super) fn cards(&mut self, ui: &mut Ui, artists: bool) {
        heading(
            ui,
            if artists {
                "Артисты"
            } else if self.page == Page::Home {
                "Новые релизы"
            } else {
                "Альбомы"
            },
        );
        let mut open = None;
        ScrollArea::horizontal()
            .id_salt(("cards", artists))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for i in 0..if artists {
                        self.content.artists.len()
                    } else {
                        self.content.albums.len()
                    } {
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
                                label(ui, name, 13., true, WHITE);
                                if !artists {
                                    label(ui, sub, 12., false, DIM)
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
                                                .color(WHITE),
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

use super::*;

impl App {
    pub(in crate::ui) fn cards(&mut self, ui: &mut Ui, artists: bool) {
        heading(
            ui,
            if artists {
                "Артисты"
            } else {
                "Альбомы"
            },
        );
        let show_wave = artists && self.page != Page::Search;
        let mut open = None;
        let mut wave = None;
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
                            vec2(142., if show_wave { 211. } else if artists { 170. } else { 190. }),
                            Layout::top_down(Align::Min),
                            |ui| {
                                if self
                                    .cover(ui, url.as_deref(), 142., artists)
                                    .on_hover_cursor(CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    open = Some((page.clone(), name.clone()))
                                }
                                label(ui, &name, 13., true, ink());
                                if let Page::Artist(id) = &page {
                                    if show_wave && artist_wave_button(ui, id) {
                                        wave = Some((format!("artist:{id}"), name));
                                    }
                                } else {
                                    label(ui, sub, 12., false, ink_dim())
                                }
                            },
                        );
                        ui.add_space(8.);
                    }
                });
            });
        if let Some((station, name)) = wave {
            self.open_station(station, &name);
        } else if let Some((p, name)) = open {
            self.open(p, &name)
        }
    }
    pub(in crate::ui) fn artist_albums_grid(&mut self, ui: &mut Ui, limit: usize) {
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

    pub(in crate::ui) fn playlist_indices(&self, hidden: bool) -> Vec<usize> {
        self.playlists.iter().enumerate().filter_map(|(i, playlist)| {
            let owner = playlist.owner_uid.unwrap_or(self.uid);
            (self.prefs.playlist_hidden(self.uid, owner, playlist.kind) == hidden).then_some(i)
        }).collect()
    }

    pub(in crate::ui) fn playlist_cards(&mut self, ui: &mut Ui, hidden: bool) {
        let indices = self.playlist_indices(hidden);
        ScrollArea::horizontal()
            .id_salt(("playlists", hidden))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for i in indices {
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
                                let owner = p.owner_uid.unwrap_or(self.uid);
                                let pin = super::pins::SidebarPin::playlist(owner, p.kind, &p.title, p.cover_url.as_deref());
                                art.clone().union(title.clone()).context_menu(|ui| self.sidebar_pin_menu(ui, pin));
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

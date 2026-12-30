use super::*;

pub(super) fn artist_wave_button(ui: &mut Ui, id: &str) -> bool {
    !id.is_empty() && outline_button(ui, &format!("{WAVE_SINE}  Моя волна"), 119.)
}

impl App {
    pub(super) fn artist_heart(&mut self, ui: &mut Ui, id: &str) {
        if self.uid <= 0 || id.is_empty() {
            return;
        }
        let fav = &self.view.favourites;
        if fav.loading && !fav.ready {
            ui.spinner();
            return;
        }
        let liked = fav.list.iter().any(|a| a.id == id);
        let (glyph, tip, color) = if !fav.ready {
            (HEART, "Обновить подписки", ink_dim())
        } else if liked {
            (HEART_FILL, "Убрать из коллекции", self.accent())
        } else {
            (HEART, "Добавить артиста в коллекцию", ink())
        };
        if ui
            .add_enabled_ui(!fav.pending.contains(id), |ui| icon(ui, glyph, tip, color))
            .inner
        {
            if !fav.ready {
                self.load_favourite_artists();
                return;
            }
            self.toggle_artist(ArtistDto {
                id: id.into(),
                name: self.content.title.clone(),
                cover_url: self.content.cover.clone(),
            });
        }
    }

    pub(super) fn artist_actions(&mut self, ui: &mut Ui) {
        ui.add_space(7.);
        ui.horizontal_wrapped(|ui| {
            let links = &self.content.artist_profile.links;
            if !links.is_empty() {
                ui.menu_button(
                    format!("Ссылки и соцсети  {}", links.len()),
                    |ui| {
                        ui.set_min_width(145.);
                        for link in links {
                            if ui.button(&link.title).clicked() {
                                open_artist_link(&link.href);
                                ui.close_menu();
                            }
                        }
                    },
                );
            }
            if outline_button(ui, "Подробнее", 104.) {
                self.view.artist_details_open = true;
            }
        });
    }

    pub(super) fn artist_details(&mut self, ctx: &Context) {
        if !self.view.artist_details_open {
            return;
        }
        let Page::Artist(id) = self.page.clone() else {
            self.view.artist_details_open = false;
            return;
        };
        let mut close = false;
        let width = (ctx.screen_rect().width() - 48.).clamp(240., 510.);
        let modal = Modal::new(Id::new("artist-details"))
            .frame(
                egui::Frame::new()
                    .fill(surface())
                    .corner_radius(12.)
                    .inner_margin(16),
            )
            .show(ctx, |ui| {
                ui.set_width(width);
                let cover = self.content.cover.clone();
                let title = self.content.title.clone();
                ui.horizontal(|ui| {
                    if self.cover(ui, cover.as_deref(), 44., true).clicked() {
                        let photos = if self.content.photos.is_empty() {
                            cover.into_iter().collect()
                        } else {
                            self.content.photos.clone()
                        };
                        self.open_artwork(&title, photos);
                    }
                    ui.vertical(|ui| {
                        label(ui, &title, 17., true, ink());
                        label(ui, &self.content.genres, 12., false, ink_dim());
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        close = icon(ui, X, "Закрыть", ink_dim());
                        self.artist_heart(ui, &id);
                    });
                });
                ui.add_space(10.);
                ScrollArea::vertical()
                    .max_height(ctx.screen_rect().height() * 0.62)
                    .show(ui, |ui| {
                        let profile = &self.content.artist_profile;
                        for (name, value) in [
                            ("Слушателей в месяц", profile.listeners),
                            ("Лайков", profile.likes),
                            ("Треков", profile.tracks),
                            ("Альбомов", profile.albums),
                        ] {
                            if let Some(value) = value {
                                ui.horizontal(|ui| {
                                    label(ui, name, 13., false, ink_dim());
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        label(ui, value.to_string(), 14., true, ink());
                                    });
                                });
                                ui.add_space(5.);
                            }
                        }
                        if !self.content.bio.is_empty() {
                            ui.add_space(8.);
                            label(ui, "Об артисте", 14., true, ink());
                            ui.add(Label::new(RichText::new(&self.content.bio).size(13.)).wrap());
                        }
                        ui.add_space(8.);
                        ui.horizontal_wrapped(|ui| {
                            for genre in &profile.genres {
                                label(ui, genre, 12., true, ink_dim());
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            for link in &profile.links {
                                if ui.link(&link.title).clicked() {
                                    open_artist_link(&link.href);
                                }
                            }
                        });
                        ui.add_space(10.);
                        label(ui, format!("id {id}"), 11., false, ink_muted());
                    });
            });
        if close || modal.should_close() || self.view.artwork_viewer.is_some() {
            self.view.artist_details_open = false;
        }
    }
}

fn open_artist_link(href: &str) {
    if let Ok(url) = reqwest::Url::parse(href) {
        if matches!(url.scheme(), "http" | "https") && url.has_host() {
            let _ = webbrowser::open(url.as_str());
        }
    }
}

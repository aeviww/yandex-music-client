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
            .add_enabled_ui(!fav.pending.contains(id), |ui| tool_button(ui, glyph, tip, color))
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

    pub(super) fn artist_details(&mut self, ctx: &Context) {
        if !self.view.artist_details_open {
            return;
        }
        let Page::Artist(_) = self.page else {
            self.view.artist_details_open = false;
            return;
        };
        let mut close = false;
        let width = (ctx.screen_rect().width() - 48.).clamp(240., 510.);
        let modal = Modal::new(Id::new("artist-details"))
.frame(dialog().inner_margin(20))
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
                        if !profile.links.is_empty() {
                            ui.add_space(12.);
                            label(ui, "Ссылки и соцсети", 14., true, ink());
                            for link in &profile.links {
                                if track_list::menu_item(ui, social_icon(link.network.as_deref()), &link.title) {
                                    open_artist_link(&link.href);
                                }
                            }
                        }
                    });
            });
        if close || modal.should_close() || self.view.artwork_viewer.is_some() {
            self.view.artist_details_open = false;
        }
    }
}

fn social_icon(network: Option<&str>) -> &'static str {
    match network {
        Some("vk" | "vkontakte") => "\u{e100}",
        Some("telegram") => "\u{e101}",
        Some("instagram") => "\u{e102}",
        Some("youtube") => "\u{e103}",
        Some("twitter" | "x") => "\u{e104}",
        Some("tiktok") => "\u{e105}",
        Some("facebook") => "\u{e106}",
        Some("soundcloud") => "\u{e107}",
        Some("spotify") => "\u{e108}",
        Some("apple" | "applemusic" | "apple_music") => "\u{e109}",
        Some("bandcamp") => "\u{e10a}",
        Some("twitch") => "\u{e10b}",
        Some("ok" | "odnoklassniki") => "\u{e10c}",
        _ => LINK_SIMPLE,
    }
}

fn open_artist_link(href: &str) {
    if let Ok(url) = reqwest::Url::parse(href) {
        if matches!(url.scheme(), "http" | "https") && url.has_host() {
            let _ = webbrowser::open(url.as_str());
        }
    }
}

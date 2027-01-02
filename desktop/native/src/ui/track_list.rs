mod rows;
use super::*;

#[test]
fn track_menu_opens_from_player_and_lyrics() {
    use egui::{epaint::Shape, Event, PointerButton, RawInput};

    fn text_position(shapes: &[egui::epaint::ClippedShape], text: &str) -> Option<Pos2> {
        fn find(shape: &Shape, text: &str) -> Option<Pos2> {
            match shape {
                Shape::Text(label) if label.galley.text() == text => {
                    Some(label.pos + label.galley.size() / 2.)
                }
                Shape::Vec(shapes) => shapes.iter().find_map(|shape| find(shape, text)),
                _ => None,
            }
        }
        shapes.iter().find_map(|shape| find(&shape.shape, text))
    }

    for (lyrics, fullscreen, target, button) in [
        (false, false, "Тестовый трек", PointerButton::Secondary),
        (false, false, MUSIC_NOTES_SIMPLE, PointerButton::Secondary),
        (false, false, DOTS_THREE, PointerButton::Primary),
        (true, false, "Строка текста", PointerButton::Secondary),
        (true, true, "Строка текста", PointerButton::Secondary),
    ] {
        let ctx = Context::default();
        super::style(&ctx);
        let logo = ctx.load_texture(
            "test-logo",
            ColorImage::new([1, 1], Color32::WHITE),
            Default::default(),
        );
        let (tx, rx) = std::sync::mpsc::channel();
        let mut app = App::from_prefs(ctx.clone(), Prefs::default(), logo, tx, rx);
        app.player.queue.push(TrackDto {
            id: "local:test.opus".into(),
            title: "Тестовый трек".into(),
            ..Default::default()
        });
        app.page = if lyrics { Page::Lyrics } else { Page::Home };
        app.view.fullscreen = fullscreen;
        app.content.lyrics.push(LyricsLineDto {
            time_ms: 1000,
            text: "Строка текста".into(),
        });

        let mut frame = |events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 800.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    if lyrics {
                        app.lyrics_screen(ctx);
                    } else {
                        app.player_bar(ctx);
                    }
                },
            )
        };
        frame(vec![]);
        let shapes = frame(vec![]).shapes;
        let pos = text_position(&shapes, target).unwrap_or_else(|| panic!("Missing {target}"));
        for pressed in [true, false] {
            frame(vec![
                Event::PointerMoved(pos),
                Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE },
            ]);
        }
        assert!(
            text_position(&frame(vec![]).shapes, "Копировать данные трека").is_some(),
            "Menu did not open for {target}, fullscreen={fullscreen}"
        );
    }
}

#[derive(Clone, Copy)]
enum PlaylistEdit {
    Insert,
    Remove(usize),
    Move(usize, usize),
}

pub(super) fn menu_item(ui: &mut Ui, glyph: &str, title: &str) -> bool {
    menu_row(ui, glyph, title, None)
}

fn menu_row(
    ui: &mut Ui,
    glyph: &str,
    title: &str,
    thumbnail: Option<(Option<TextureId>, bool)>,
) -> bool {
    let height = if thumbnail.is_some() { 32. } else { 27. };
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let highlighted = ui.is_enabled() && (response.hovered() || response.has_focus());
    if highlighted {
        ui.painter()
            .rect_filled(rect, studio::corners().rows, surface_hover());
    }
    let painter = ui.painter().with_clip_rect(rect.shrink2(vec2(5., 0.)));
    let name_left = if let Some((texture, round)) = thumbnail {
        let photo = Rect::from_center_size(rect.left_center() + vec2(17., 0.), Vec2::splat(22.));
        let radius = if round { 11. } else { 4. };
        if let Some(texture) = texture {
            Image::new((texture, photo.size()))
                .corner_radius(radius)
                .paint_at(ui, photo);
        } else {
            painter.rect_filled(photo, radius, divider());
            painter.text(
                photo.center(),
                Align2::CENTER_CENTER,
                glyph,
                font(11., false),
                ink_dim(),
            );
        }
        35.
    } else {
        painter.text(
            rect.left_center() + vec2(16., 0.),
            Align2::CENTER_CENTER,
            glyph,
            font(15., false),
            if highlighted { ink() } else { ink_muted() },
        );
        32.
    };
    let mut text = egui::text::LayoutJob::simple_singleline(
        title.into(),
        font(12., false),
        if !ui.is_enabled() {
            ink_muted()
        } else if highlighted {
            ink()
        } else {
            ink_dim()
        },
    );
    text.wrap.max_width = (rect.width() - name_left - 8.).max(1.);
    text.wrap.max_rows = 1;
    text.wrap.break_anywhere = true;
    let galley = painter.layout_job(text);
    let truncated = galley.elided;
    painter.galley(
        rect.left_center() + vec2(name_left, -galley.size().y / 2.),
        galley,
        ink(),
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), title));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if truncated {
        response.on_hover_text(title).clicked()
    } else {
        response.clicked()
    }
}

fn style_track_menu(ui: &mut Ui) {
    ui.set_width(228.);
    ui.spacing_mut().item_spacing.y = 1.;
    ui.spacing_mut().button_padding = vec2(9., 5.);
    ui.spacing_mut().interact_size.y = 27.;
}

impl App {
    pub(super) fn track_menu(
        &mut self,
        response: Response,
        t: &TrackDto,
        playlist_row: Option<((i64, i64), usize)>,
    ) -> bool {
        self.show_track_menu(t, playlist_row, |contents| {
            response.context_menu(contents);
        })
    }

    pub(super) fn track_menu_button(&mut self, ui: &mut Ui, track: &TrackDto) {
        self.show_track_menu(track, None, |contents| {
            ui.scope(|ui| {
                ui.spacing_mut().button_padding = vec2(2., 0.);
                let button = Button::new(
                    RichText::new(DOTS_THREE).font(font(16., false)).color(ink_dim()),
                ).frame(false);
                egui::menu::menu_custom_button(ui, button, contents)
                    .response
                    .on_hover_text("Действия с треком");
            });
        });
    }

    fn show_track_menu(
        &mut self,
        t: &TrackDto,
        playlist_row: Option<((i64, i64), usize)>,
        show: impl FnOnce(&mut dyn FnMut(&mut Ui)),
    ) -> bool {
        let mut menu_action = None;
        let mut edit = None;
        let liked = self.liked.contains(&t.id);
        let rateable = self.uid != 0
            && !t.id.is_empty()
            && !t.id.starts_with("local:")
            && !t.id.starts_with("neuro:");
        show(&mut |ui| {
            style_track_menu(ui);
            let section =
                |ui: &mut Ui, icon: &str, title: &str, content: &mut dyn FnMut(&mut Ui)| {
                    ui.menu_button(
                        RichText::new(format!("{icon}   {title}"))
                            .font(font(12., false))
                            .color(ink_dim()),
                        |ui| {
                            style_track_menu(ui);
                            content(ui);
                        },
                    );
                };

            if rateable
                && menu_item(
                    ui,
                    if liked { HEART_FILL } else { HEART },
                    if liked {
                        "Убрать из «Мне нравится»"
                    } else {
                        "Нравится"
                    },
                )
            {
                self.rate_item(t, false);
                ui.close_menu();
            }
            if rateable
                && menu_item(
                    ui,
                    THUMBS_DOWN,
                    if self.is_disliked(&t.id) {
                        "Убрать из «Не нравится»"
                    } else {
                        "Не нравится"
                    },
                )
            {
                self.rate_item(t, true);
                ui.close_menu();
            }
            if menu_item(ui, PLAY_CIRCLE, "Слушать следующим") {
                let next = (self.player.index + 1).min(self.player.queue.len());
                self.enqueue_track(t.clone(), next);
                ui.close_menu();
            }
            if menu_item(ui, LIST_PLUS, "Добавить в очередь") {
                self.enqueue_track(t.clone(), self.player.queue.len());
                ui.close_menu();
            }
            if rateable && menu_item(ui, LINK_SIMPLE, "Поделиться") {
                self.begin_share(t.clone());
                ui.close_menu();
            }
            if menu_item(ui, MUSIC_NOTES_SIMPLE, "Копировать данные трека") {
                let name = artist(t);
                let value = if name.trim().is_empty() {
                    t.title.clone()
                } else {
                    format!("{}{}{}", name, self.prefs.copy_separator, t.title)
                };
                ui.ctx().copy_text(value);
                ui.close_menu();
            }
            if !rateable {
                return;
            }
            if self.can_edit_track(t) && menu_item(ui, PENCIL, "Изменить название и исполнителя") {
                self.view.track_edit = Some(TrackEdit::new(t));
                ui.close_menu();
            }

            if let Some((key, _)) = playlist_row {
                let pinned = self.playlist_track_pins(key).is_some_and(|pins| pins.contains(&t.id));
                if menu_item(ui, if pinned { PUSH_PIN_SLASH } else { PUSH_PIN },
                    if pinned { "Открепить в плейлисте" } else { "Закрепить в плейлисте" }) {
                    self.toggle_playlist_track_pin(key, &t.id);
                    ui.close_menu();
                }
            }
            let pins = &self.view.track_pins;
            if pins.ready && !pins.loading {
                let pinned = pins.tracks.iter().any(|pin| pin.id == t.id);
                if menu_item(ui, if pinned { PUSH_PIN_SLASH } else { PUSH_PIN },
                    if pinned { "Открепить в сайдбаре" } else { "Закрепить в сайдбаре" }) {
                    self.toggle_track_pin(t.clone());
                    ui.close_menu();
                }
            }

            ui.separator();
            let editable = playlist_row.filter(|((owner, kind), _)| *owner == self.uid && *kind > 0);
            if t.album_id.is_some() || editable.is_some() {
                section(ui, PLAYLIST, "Плейлисты", &mut |ui| {
                    if let Some((key, index)) = editable {
                        let pending = self.view.playlist_edits.contains(&key) || self.loading;
                        ui.add_enabled_ui(!pending, |ui| {
                            let last = self.content.tracks.len().saturating_sub(1);
                            section(
                                ui,
                                ARROWS_DOWN_UP,
                                "Переместить трек",
                                &mut |ui| {
                                    for (target, title) in [
                                        (0, "В начало"),
                                        (index.saturating_sub(1), "На позицию выше"),
                                        ((index + 1).min(last), "На позицию ниже"),
                                        (last, "В конец"),
                                    ] {
                                        ui.add_enabled_ui(target != index, |ui| {
                                            if menu_item(ui, ARROWS_DOWN_UP, title) {
                                                edit =
                                                    Some((key, PlaylistEdit::Move(index, target)));
                                                ui.close_menu();
                                            }
                                        });
                                    }
                                },
                            );
                            if menu_item(ui, TRASH, "Удалить из плейлиста") {
                                edit = Some((key, PlaylistEdit::Remove(index)));
                                ui.close_menu();
                            }
                        });
                        ui.separator();
                    }
                    if t.album_id.is_some() {
                        self.playlist_targets(ui, t);
                    }
                });
            }
            if let Some(id) = &t.album_id {
                if menu_item(ui, VINYL_RECORD, "Открыть релиз") {
                    menu_action = Some((
                        Page::Album(id.clone()),
                        String::new(),
                        t.album_title.clone().unwrap_or_else(|| "Релиз".into()),
                    ));
                    ui.close_menu();
                }
            }
            let artists: Vec<_> = t
                .artists
                .iter()
                .filter(|artist| !artist.id.is_empty())
                .collect();
            if let [ar] = artists.as_slice() {
                if self.menu_artist(ui, ar, &format!("К артисту · {}", ar.name)) {
                    menu_action =
                        Some((Page::Artist(ar.id.clone()), String::new(), ar.name.clone()));
                    ui.close_menu();
                }
            } else if !artists.is_empty() {
                section(ui, USERS_THREE, "Исполнители", &mut |ui| {
                    for artist in &artists {
                        if self.menu_artist(ui, artist, &artist.name) {
                            menu_action = Some((
                                Page::Artist(artist.id.clone()),
                                String::new(),
                                artist.name.clone(),
                            ));
                            ui.close_menu();
                        }
                    }
                });
            }
            section(ui, WAVE_SINE, "Волна и похожие", &mut |ui| {
                if menu_item(ui, WAVE_SINE, "Моя волна по треку") {
                    menu_action = Some((Page::Wave, format!("track:{}", t.id), t.title.clone()));
                    ui.close_menu();
                }
                if let Some(artist) = artists.first() {
                    if menu_item(ui, WAVE_SINE, "Волна по артисту") {
                        menu_action = Some((
                            Page::Wave,
                            format!("artist:{}", artist.id),
                            artist.name.clone(),
                        ));
                        ui.close_menu();
                    }
                }
                if let Some(station) = t.album_id.as_deref().and_then(super::catalog_actions::album_wave_station) {
                    if menu_item(ui, WAVE_SINE, "Волна по альбому") {
                        menu_action = Some((
                            Page::Wave,
                            station,
                            t.album_title.clone().unwrap_or_else(|| "Альбом".into()),
                        ));
                        ui.close_menu();
                    }
                }
                if menu_item(ui, SPARKLE, "Похожие треки") {
                    menu_action = Some((
                        Page::Similar(t.id.clone()),
                        String::new(),
                        "Похожие треки".into(),
                    ));
                    ui.close_menu();
                }
            });
            section(ui, DOTS_THREE, "Ещё", &mut |ui| {
                if menu_item(ui, LINK_SIMPLE, "Скопировать ссылку") {
                    ui.ctx().copy_text(share::track_url(t));
                    ui.close_menu();
                }
                if let Some(cover) = t.cover_url_large.as_ref().or(t.cover_url.as_ref()) {
                    if menu_item(ui, ARROWS_OUT_SIMPLE, "Открыть обложку") {
                        self.open_artwork(&t.title, [cover.clone()]);
                        ui.close_menu();
                    }
                }
                self.censor_menu(ui, t);
            });
        });
        if let Some((key, action)) = edit {
            self.edit_playlist(key, action, t.clone());
        }
        let Some((page, station, title)) = menu_action else {
            return false;
        };
        if page == Page::Wave {
            self.open_station(station, &format!("Волна: {title}"));
        } else if self.page != page {
            self.open(page, &title);
        }
        true
    }

    fn menu_artist(&mut self, ui: &mut Ui, artist: &ArtistDto, title: &str) -> bool {
        let cover = artist.cover_url.clone().or_else(|| {
            if let Some(known) = self.view.artist_menu_art.get(&artist.id) {
                return known.clone();
            }
            if self.view.artist_menu_art.len() >= 256 {
                self.view.artist_menu_art.clear();
            }
            let id = artist.id.clone();
            self.view.artist_menu_art.insert(id.clone(), None);
            let api = self.api.clone();
            self.task(
                async move { api.artist_cover(&id).await.map(|cover| (id, cover)) },
                |app, result| {
                    if let Ok((id, cover)) = result {
                        app.view.artist_menu_art.insert(id, cover);
                    }
                },
            );
            None
        });
        let photo = cover.as_deref().and_then(|url| self.art(url));
        let initial: String = artist
            .name
            .chars()
            .next()
            .into_iter()
            .flat_map(char::to_uppercase)
            .collect();
        menu_row(ui, &initial, title, Some((photo, true)))
    }

    fn playlist_targets(&mut self, ui: &mut Ui, track: &TrackDto) {
        let uid = self.uid;
        let lists: Vec<_> = self
            .playlists
            .iter()
            .filter(|p| p.owner_uid.unwrap_or(uid) == uid && p.kind > 0 && !self.prefs.playlist_hidden(uid, uid, p.kind))
            .map(|p| (p.kind, p.title.clone(), p.cover_url.clone()))
            .collect();
        if lists.is_empty() {
            label(ui, "Нет своих плейлистов", 12., false, ink_dim());
            return;
        }
        let count = 6;
        let pages = lists.len().div_ceil(count);
        let id = ui.id().with(("playlist-target-page", &track.id));
        let mut page = ui
            .data_mut(|data| data.get_temp::<usize>(id).unwrap_or(0))
            .min(pages - 1);
        ui.horizontal(|ui| {
            label(ui, "Добавить в плейлист", 12., true, ink());
            if pages > 1 {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add_enabled(page + 1 < pages, Button::new(CARET_RIGHT).frame(false))
                        .clicked()
                    {
                        page += 1;
                    }
                    if ui
                        .add_enabled(page > 0, Button::new(CARET_LEFT).frame(false))
                        .clicked()
                    {
                        page -= 1;
                    }
                    label(ui, format!("{} / {pages}", page + 1), 11., false, ink_dim());
                });
            }
        });
        ui.data_mut(|data| data.insert_temp(id, page));
        for (kind, title, cover) in lists.iter().skip(page * count).take(count) {
            let key = (uid, *kind);
            ui.add_enabled_ui(!self.view.playlist_edits.contains(&key), |ui| {
                let photo = cover.as_deref().and_then(|url| self.art(url));
                if menu_row(ui, PLAYLIST, title, Some((photo, false))) {
                    self.edit_playlist(key, PlaylistEdit::Insert, track.clone());
                    ui.close_menu();
                }
            });
        }
    }

    fn enqueue_track(&mut self, track: TrackDto, at: usize) {
        self.player.queue.insert(at, track.clone());
        if self.page == Page::Queue {
            self.content.tracks.insert(at, track);
        }
    }

    fn edit_playlist(&mut self, key: (i64, i64), edit: PlaylistEdit, track: TrackDto) {
        if key.0 != self.uid || !self.view.playlist_edits.insert(key) {
            return;
        }
        let (owner, kind) = key;
        let auth = self.auth_rev;
        let api = self.api.clone();
        let expected = match edit {
            PlaylistEdit::Move(..) => self.content.tracks.iter().map(|t| t.id.clone()).collect(),
            _ => Vec::new(),
        };
        let page = Page::Playlist(owner, kind);
        let previous = (self.page == page).then(|| self.content.tracks.clone());
        let tracks = &mut self.content.tracks;
        let (message, delta) = match edit {
            PlaylistEdit::Insert => {
                if previous.is_some() {
                    tracks.insert(0, track.clone());
                }
                ("Трек добавлен в плейлист", 1)
            }
            PlaylistEdit::Remove(index) => {
                if previous.is_some() && index < tracks.len() {
                    tracks.remove(index);
                }
                ("Трек удалён из плейлиста", -1)
            }
            PlaylistEdit::Move(from, to) => {
                if previous.is_some() && from < tracks.len() && to < tracks.len() {
                    let moved = tracks.remove(from);
                    tracks.insert(to, moved);
                }
                ("Трек перемещён", 0)
            }
        };
        let old_count = self
            .playlists
            .iter_mut()
            .find(|p| p.kind == kind && p.owner_uid.unwrap_or(owner) == owner)
            .map(|p| {
                let old = p.track_count;
                p.track_count = (old + delta).max(0);
                old
            });
        let playlist = self.playlist_undo_artwork(owner, kind);
        let name = match (track.title.trim(), playlist.name()) {
            ("", playlist) => playlist.to_owned(),
            (track, "") => track.to_owned(),
            (track, playlist) => format!("{track} · {playlist}"),
        };
        let artwork = undo::Artwork::track(&track).with_name(name);
        let album = track.album_id.unwrap_or_else(|| track.id.clone());
        self.mutation(
            message,
            artwork,
            move |app| {
                app.view.pending_tracks.remove(&key);
                app.view.playlist_edits.remove(&key);
                if let Some(old) = old_count {
                    if let Some(p) = app
                        .playlists
                        .iter_mut()
                        .find(|p| p.kind == kind && p.owner_uid.unwrap_or(owner) == owner)
                    {
                        p.track_count = old;
                    }
                }
                if app.page == page {
                    if let Some(tracks) = previous {
                        app.content.tracks = tracks;
                    }
                }
            },
            async move {
                match edit {
                    PlaylistEdit::Insert => {
                        api.playlist_insert(owner, kind, 0, &track.id, &album).await
                    }
                    PlaylistEdit::Remove(index) => {
                        api.playlist_delete(owner, kind, index as i64, &track.id)
                            .await
                    }
                    PlaylistEdit::Move(from, to) => {
                        api.playlist_move(owner, kind, from, to, &expected).await
                    }
                }?;
                api.playlist_tracks(owner, kind).await
            },
            move |app, result| {
                if app.auth_rev != auth {
                    return;
                }
                app.view.pending_tracks.remove(&key);
                app.view.playlist_edits.remove(&key);
                match result {
                    Ok(tracks) => {
                        if let Some(playlist) = app
                            .playlists
                            .iter_mut()
                            .find(|p| p.kind == kind && p.owner_uid.unwrap_or(owner) == owner)
                        {
                            playlist.track_count = tracks.len() as i64;
                        }
                        app.view.catalog_cache.save_playlist(key, &tracks);
                        app.view.catalog_cache.save_playlist_index(&app.playlists);
                        if app.page == Page::Library {
                            app.content.library.replace_playlist(kind, &tracks);
                        }
                        if app.page == Page::Playlist(owner, kind) {
                            app.rev += 1;
                            app.loading = false;
                            app.view.refreshing_catalog = false;
                            app.content.tracks = tracks;
                        }
                    }
                    Err(error) => app.error = error,
                }
            },
        );
    }

    fn censor_menu(&mut self, ui: &mut Ui, t: &TrackDto) {
        if self.prefs.censor && media::censor_available(&t.id) {
            let key = t.id.split(':').next().unwrap_or(&t.id);
            let original = self.prefs.censor_original.contains(key);
            if ui
                .selectable_label(original, "Версия Яндекс Музыки")
                .clicked()
            {
                self.set_censor_original(&t.id, true);
                ui.close_menu();
            }
            if ui
                .selectable_label(!original, "Без цензуры · FckCensor")
                .clicked()
            {
                self.set_censor_original(&t.id, false);
                ui.close_menu();
            }
            ui.separator();
        }
    }
}

pub(super) fn matching_rows(tracks: &[TrackDto], filter: &str, limit: usize) -> Vec<usize> {
    let q = filter.trim().to_lowercase();
    tracks
        .iter()
        .enumerate()
        .filter(|(_, t)| {
            q.is_empty()
                || format!(
                    "{} {} {}",
                    t.title,
                    artist(t),
                    t.album_title.as_deref().unwrap_or("")
                )
                .to_lowercase()
                .contains(&q)
        })
        .map(|(i, _)| i)
        .take(limit)
        .collect()
}

#[test]
fn filtered_tracks_keep_queue_indices() {
    let tracks = ["Зима", "Лето", "Зима"].map(|title| TrackDto {
        title: title.into(),
        ..Default::default()
    });
    assert_eq!(matching_rows(&tracks, " зИМа ", 3), [0, 2]);
    assert_eq!(matching_rows(&tracks, "", 2), [0, 1]);
}

use super::track_list::menu_item;
use super::*;

#[derive(Default)]
pub(crate) struct CatalogActions {
    rename: Option<Rename>,
    playlist_confirmation: Option<PlaylistConfirmation>,
    trailer: Option<Trailer>,
    trailer_pending: bool,
    trailer_error: String,
    saved: Option<Box<Player>>,
    was_playing: bool,
    stats_active: bool,
}

struct Rename {
    owner: i64,
    kind: i64,
    original: String,
    draft: String,
}
#[derive(Clone, Copy)]
enum PlaylistChange {
    Visibility(bool),
    Clear,
    Delete,
}
struct PlaylistConfirmation {
    owner: i64,
    kind: i64,
    title: String,
    change: PlaylistChange,
}

struct Trailer {
    page: Page,
    title: String,
    tracks: Vec<TrackDto>,
}

fn playlist_station(owner: i64, kind: i64) -> String {
    if owner > 0 {
        format!("playlist:{owner}:{kind}")
    } else {
        format!("playlist:{kind}")
    }
}

pub(super) fn album_wave_station(id: &str) -> Option<String> {
    let id = id.trim();
    if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let id = id.parse::<u64>().ok().filter(|id| *id != 0)?;
    Some(format!("album:{id}"))
}

impl App {
    pub(super) fn catalog_action_buttons(&mut self, ui: &mut Ui, page: &Page) {
        let title = self.content.title.clone();
        let playlist = match page {
            Page::Playlist(owner, kind) => Some((*owner, *kind)),
            _ => None,
        };
        if let Some((owner, kind)) = playlist {
            if outline_button(ui, &format!("{WAVE_SINE}  Волна"), 85.) {
                self.open_station(playlist_station(owner, kind), &title);
            }
        } else if let Page::Album(id) = page {
            if let Some(station) = album_wave_station(id) {
                if outline_button(ui, &format!("{WAVE_SINE}  Моя волна"), 119.) {
                    self.open_station(station, &title);
                }
            }
        }
        if matches!(page, Page::Playlist(..) | Page::Album(_)) {
            if ui
                .add_enabled_ui(
                    !self.view.catalog_actions.trailer_pending && !self.together.active(),
                    |ui| outline_button(ui, &format!("{PLAY_CIRCLE}  Трейлер"), 106.),
                )
                .inner
            {
                self.request_catalog_trailer(page.clone(), title.clone());
            }
        }
    }

    pub(super) fn catalog_menu_button(&mut self, ui: &mut Ui, page: &Page) {
        if !matches!(page, Page::Playlist(..) | Page::Artist(_) | Page::Album(_)) {
            return;
        }
        let title = self.content.title.clone();
        let playlist = match page {
            Page::Playlist(owner, kind) => Some((*owner, *kind)),
            _ => None,
        };
        let page = page.clone();
        tool_menu(ui, DOTS_THREE, "Ещё", 236., |ui| {
                if let Some((owner, kind)) = playlist {
                    if owner == self.uid
                        && owner > 0
                        && kind > 0
                        && menu_item(ui, PENCIL, "Переименовать")
                    {
                        self.view.catalog_actions.rename = Some(Rename {
                            owner,
                            kind,
                            original: title.clone(),
                            draft: title.clone(),
                        });
                        ui.close_menu();
                    }
                    if menu_item(ui, LINK_SIMPLE, "Скопировать название") {
                        ui.ctx().copy_text(title.clone());
                        ui.close_menu();
                    }
                    if menu_item(ui, LINK_SIMPLE, "Скопировать ссылку") {
                        ui.ctx().copy_text(if owner > 0 {
                            format!("https://music.yandex.ru/users/{owner}/playlists/{kind}")
                        } else {
                            format!("https://music.yandex.ru/playlists/{kind}")
                        });
                        ui.close_menu();
                    }
                    if !self.content.tracks.is_empty()
                        && menu_item(ui, LIST_PLUS, "Добавить всё в очередь")
                    {
                        self.player.queue.extend(self.content.tracks.clone());
                        ui.close_menu();
                    }
                    if menu_item(ui, WAVE_SINE, "Моя волна по плейлисту") {
                        self.open_station(playlist_station(owner, kind), &title);
                        ui.close_menu();
                    }
                    if menu_item(ui, SPARKLE, "Похожее на плейлист") {
                        self.play_playlist_recommendations(owner, kind);
                        ui.close_menu();
                    }
                    if let Some(pin) = self.catalog_pin_for_page() {
                        self.sidebar_pin_menu_items(ui, pin);
                    }
                    if owner == self.uid && owner > 0 && kind > 0 {
                        ui.separator();
                        for (glyph, name, change) in [
                            (USER, "Сделать публичным", PlaylistChange::Visibility(true)),
                            (USER, "Сделать личным", PlaylistChange::Visibility(false)),
                            (TRASH, "Очистить плейлист", PlaylistChange::Clear),
                            (TRASH, "Удалить плейлист", PlaylistChange::Delete),
                        ] {
                            if menu_item(ui, glyph, name) {
                                self.view.catalog_actions.playlist_confirmation =
                                    Some(PlaylistConfirmation {
                                        owner,
                                        kind,
                                        title: title.clone(),
                                        change,
                                    });
                                ui.close_menu();
                            }
                        }
                    }
                } else if let Page::Artist(id) = &page {
                    if menu_item(ui, SHUFFLE, "Перемешать") {
                        self.play_artist(id, true);
                        ui.close_menu();
                    }
                    if ui.add_enabled_ui(
                        !self.view.catalog_actions.trailer_pending && !self.together.active(),
                        |ui| menu_item(ui, PLAY_CIRCLE, "Трейлер"),
                    ).inner {
                        self.request_catalog_trailer(page.clone(), title.clone());
                        ui.close_menu();
                    }
                    if !self.content.tracks.is_empty()
                        && menu_item(ui, LIST_PLUS, "Популярное в очередь")
                    {
                        self.player.queue.extend(self.content.tracks.clone());
                        ui.close_menu();
                    }
                    if menu_item(ui, MUSIC_NOTES_SIMPLE, "Все треки артиста") {
                        self.open(
                            Page::ArtistTracks(id.clone()),
                            &format!("{title} · Все треки"),
                        );
                        ui.close_menu();
                    }
                    if menu_item(ui, LINK_SIMPLE, "Скопировать имя") {
                        ui.ctx().copy_text(title.clone());
                        ui.close_menu();
                    }
                    if menu_item(ui, LINK_SIMPLE, "Скопировать ссылку") {
                        ui.ctx()
                            .copy_text(format!("https://music.yandex.ru/artist/{id}"));
                        ui.close_menu();
                    }
                    if let Some(pin) = self.catalog_pin_for_page() {
                        self.sidebar_pin_menu_items(ui, pin);
                    }
                } else if let Page::Album(id) = &page {
                    if let Some(station) = album_wave_station(id) {
                        if menu_item(ui, WAVE_SINE, "Моя волна по альбому") {
                            self.open_station(station, &title);
                            ui.close_menu();
                        }
                    }
                    if !self.content.tracks.is_empty()
                        && menu_item(ui, LIST_PLUS, "Добавить всё в очередь")
                    {
                        self.player.queue.extend(self.content.tracks.clone());
                        ui.close_menu();
                    }
                    if menu_item(ui, LINK_SIMPLE, "Скопировать ссылку") {
                        ui.ctx()
                            .copy_text(format!("https://music.yandex.ru/album/{id}"));
                        ui.close_menu();
                    }
                }
        });
        if !self.view.catalog_actions.trailer_error.is_empty() {
            ui.label(RichText::new(&self.view.catalog_actions.trailer_error).color(ink_dim()));
        }
    }

    fn rename_playlist(&mut self, owner: i64, kind: i64, original: String, title: String) {
        let title = title.trim().to_owned();
        if owner != self.uid
            || owner <= 0
            || kind <= 0
            || title.is_empty()
            || !self.view.playlist_edits.insert((owner, kind))
        {
            return;
        }
        let auth = self.auth_rev;
        let api = self.api.clone();
        let request = title.clone();
        let artwork = self.playlist_undo_artwork(owner, kind).with_name(title.clone());
        self.apply_playlist_title(owner, kind, &title);
        self.mutation(
            "Плейлист переименован",
            artwork,
            move |app| {
                app.view.pending_tracks.remove(&(owner, kind));
                app.view.playlist_edits.remove(&(owner, kind));
                app.apply_playlist_title(owner, kind, &original);
            },
            async move { api.playlist_rename(owner, kind, &request).await },
            move |app, result| {
                if app.auth_rev != auth {
                    return;
                }
                app.view.pending_tracks.remove(&(owner, kind));
                app.view.playlist_edits.remove(&(owner, kind));
                match result {
                    Ok(true) => {
                        app.apply_playlist_title(owner, kind, &title);
                        app.view.catalog_cache.save_playlist_index(&app.playlists);
                        app.save_prefs();
                    }
                    Ok(false) => app.error = "Не удалось переименовать плейлист".into(),
                    Err(error) => app.error = error,
                }
            },
        );
    }

    fn apply_playlist_title(&mut self, owner: i64, kind: i64, title: &str) {
        let page = Page::Playlist(owner, kind);
        if self.page == page {
            self.content.title = title.into();
        }
        for (p, name, _) in &mut self.back {
            if *p == page {
                *name = title.into();
            }
        }
        for p in &mut self.playlists {
            if p.kind == kind && p.owner_uid.unwrap_or(owner) == owner {
                p.title = title.into();
            }
        }
        self.rename_playlist_pin(owner, kind, title);
    }

    fn change_owned_playlist(&mut self, confirmation: PlaylistConfirmation) {
        let PlaylistConfirmation {
            owner,
            kind,
            title,
            change,
        } = confirmation;
        if owner != self.uid
            || owner <= 0
            || kind <= 0
            || !self.view.playlist_edits.insert((owner, kind))
        {
            return;
        }
        let api = self.api.clone();
        let auth = self.auth_rev;
        let page = Page::Playlist(owner, kind);
        let index = self
            .playlists
            .iter()
            .position(|p| p.kind == kind && p.owner_uid.unwrap_or(owner) == owner);
        let previous = index.map(|i| (i, self.playlists[i].clone()));
        let artwork = self.playlist_undo_artwork(owner, kind).with_name(title.clone());
        let mut tracks = None;
        let message = match change {
            PlaylistChange::Clear => {
                if let Some(i) = index {
                    self.playlists[i].track_count = 0;
                }
                if self.page == page {
                    tracks = Some(std::mem::take(&mut self.content.tracks));
                }
                "Плейлист очищен"
            }
            PlaylistChange::Delete => {
                if let Some(i) = index {
                    self.playlists.remove(i);
                }
                if self.page == page {
                    tracks = Some(std::mem::take(&mut self.content.tracks));
                }
                "Плейлист удалён"
            }
            PlaylistChange::Visibility(true) => "Плейлист сделан публичным",
            PlaylistChange::Visibility(false) => "Плейлист сделан личным",
        };
        self.mutation(
            message,
            artwork,
            move |app| {
                app.view.pending_tracks.remove(&(owner, kind));
                app.view.playlist_edits.remove(&(owner, kind));
                if let Some((index, old)) = previous {
                    if let Some(p) = app
                        .playlists
                        .iter_mut()
                        .find(|p| p.kind == kind && p.owner_uid.unwrap_or(owner) == owner)
                    {
                        *p = old;
                    } else {
                        app.playlists.insert(index.min(app.playlists.len()), old);
                    }
                }
                if app.page == page {
                    if let Some(tracks) = tracks {
                        app.content.tracks = tracks;
                    }
                }
            },
            async move {
                match change {
                    PlaylistChange::Visibility(public) => api
                        .playlist_set_visibility(owner, kind, public)
                        .await
                        .map(|_| ()),
                    PlaylistChange::Clear => api.playlist_clear(owner, kind).await.map(|_| ()),
                    PlaylistChange::Delete => api.playlist_remove(owner, kind).await.map(|_| ()),
                }
            },
            move |app, result| {
                if app.auth_rev != auth {
                    return;
                }
                app.view.pending_tracks.remove(&(owner, kind));
                app.view.playlist_edits.remove(&(owner, kind));
                if let Err(error) = result {
                    app.error = error;
                    return;
                }
                let key = (owner, kind);
                match change {
                    PlaylistChange::Clear => {
                        app.view.catalog_cache.save_playlist(key, &[]);
                        for p in &mut app.playlists {
                            if p.kind == kind && p.owner_uid.unwrap_or(owner) == owner {
                                p.track_count = 0;
                            }
                        }
                        if app.page == Page::Playlist(owner, kind) {
                            app.load(Page::Playlist(owner, kind), &title);
                        }
                    }
                    PlaylistChange::Delete => {
                        app.playlists
                            .retain(|p| p.kind != kind || p.owner_uid.unwrap_or(owner) != owner);
                        app.view.catalog_cache.save_playlist(key, &[]);
                        app.remove_playlist_pin(owner, kind);
                        app.prefs.set_playlist_hidden(app.uid, owner, kind, false);
                        app.save_prefs();
                        app.back
                            .retain(|(p, _, _)| *p != Page::Playlist(owner, kind));
                        if app.page == Page::Playlist(owner, kind) {
                            app.open(Page::Collection, "Коллекция");
                            app.back
                                .retain(|(p, _, _)| *p != Page::Playlist(owner, kind));
                        }
                    }
                    PlaylistChange::Visibility(_) => {}
                }
                app.view.catalog_cache.save_playlist_index(&app.playlists);
            },
        );
    }

    fn play_playlist_recommendations(&mut self, owner: i64, kind: i64) {
        let api = self.api.clone();
        let auth = self.auth_rev;
        let serial = self.player.serial;
        self.view.playlist_play_rev += 1;
        let rev = self.view.playlist_play_rev;
        self.task(
            async move { api.playlist_recommendations(owner, kind).await },
            move |app, result| {
                if app.auth_rev != auth
                    || app.player.serial != serial
                    || app.view.playlist_play_rev != rev
                {
                    return;
                }
                match result {
                    Ok(tracks) if !tracks.is_empty() => {
                        app.player.queue = tracks;
                        app.player.shuffle = false;
                        app.player.wave = None;
                        app.player.wave_batches.clear();
                        app.play(0);
                    }
                    Ok(_) => app.error = "Яндекс не предложил похожих треков".into(),
                    Err(error) => app.error = error,
                }
            },
        );
    }

    fn request_catalog_trailer(&mut self, page: Page, title: String) {
        if self.together.active() || self.view.catalog_actions.trailer_pending {
            return;
        }
        self.view.catalog_actions.trailer_pending = true;
        self.view.catalog_actions.trailer_error.clear();
        let auth = self.auth_rev;
        let rev = self.rev;
        let request = page.clone();
        let api = self.api.clone();
        self.task(
            async move {
                match request {
                    Page::Playlist(owner, kind) => {
                        api.playlist_trailer(owner, &kind.to_string()).await
                    }
                    Page::Artist(id) => api.artist_trailer(&id).await,
                    Page::Album(id) => api.album_trailer(&id).await,
                    _ => Err("Трейлер недоступен".into()),
                }
            },
            move |app, result| {
                app.view.catalog_actions.trailer_pending = false;
                if app.auth_rev != auth || app.rev != rev || app.page != page {
                    return;
                }
                match result {
                    Ok(trailer) if !trailer.tracks.is_empty() => {
                        app.view.catalog_actions.trailer = Some(Trailer {
                            page,
                            title,
                            tracks: trailer.tracks,
                        });
                        app.start_catalog_preview(0);
                    }
                    Ok(_) => app.view.catalog_actions.trailer_error = "Трейлер недоступен".into(),
                    Err(error) => app.view.catalog_actions.trailer_error = error,
                }
            },
        );
    }

    pub(crate) fn preview_active(&self) -> bool {
        self.view.catalog_actions.saved.is_some()
    }

    pub(super) fn catalog_dialog_open(&self) -> bool {
        self.view.catalog_actions.rename.is_some()
            || self.view.track_edit.is_some()
            || self.view.catalog_actions.trailer.is_some()
            || self.view.catalog_actions.playlist_confirmation.is_some()
    }

    fn start_catalog_preview(&mut self, index: usize) {
        if self.together.active() {
            return;
        }
        let Some(trailer) = &self.view.catalog_actions.trailer else {
            return;
        };
        if index >= trailer.tracks.len() {
            return;
        }
        if !self.preview_active() {
            if self.player.loading {
                self.error = "Дождитесь загрузки текущего трека".into();
                return;
            }
            let mut queue = trailer.tracks.clone();
            for track in &mut queue {
                if let Some(duration) = track.preview_duration_ms.filter(|d| *d > 0) {
                    track.duration_ms = Some(duration);
                }
            }
            let serial = self.player.serial + 1;
            let was_playing = self.playing();
            self.view.catalog_actions.stats_active = self.view.active == Some(self.player.serial);
            let muted = self.player.muted;
            if let Some(sink) = &self.player.sink {
                sink.pause();
            }
            let saved = std::mem::replace(
                &mut self.player,
                Player {
                    queue,
                    serial,
                    muted,
                    ..Default::default()
                },
            );
            self.view.catalog_actions.saved = Some(Box::new(saved));
            self.view.catalog_actions.was_playing = was_playing;
        }
        self.play(index);
    }

    pub(crate) fn preview_next(&mut self) {
        if self.preview_active() && self.player.index + 1 < self.player.queue.len() {
            self.play(self.player.index + 1);
        } else if let Some(sink) = &self.player.sink {
            sink.pause();
        }
    }

    pub(crate) fn close_catalog_preview(&mut self) {
        let state = &mut self.view.catalog_actions;
        state.trailer = None;
        state.trailer_error.clear();
        if let Some(saved) = state.saved.take() {
            let serial = self.player.serial + 1;
            self.player = *saved;
            let previous_serial = self.player.serial;
            self.player.serial = serial;
            // A request from before the trailer may already have been dropped.
            self.player.fetching = false;
            self.player.wave_job_session = None;
            self.player.wave_advance = false;
            self.player.wave_prefetch_serial = None;
            self.player.wave_started = (self.player.wave_started == Some(previous_serial)).then_some(serial);
            self.player.wave_ended = (self.player.wave_ended == Some(previous_serial)).then_some(serial);
            if state.was_playing {
                if let Some(sink) = &self.player.sink {
                    sink.play();
                }
            }
            self.view.active = state.stats_active.then_some(serial);
            self.view.last_tick = None;
        }
    }

    pub(super) fn catalog_dialogs(&mut self, ctx: &Context) {
        if let Some(mut rename) = self.view.catalog_actions.rename.take() {
            if rename.owner == self.uid {
                let mut action = None;
                let modal = Modal::new(Id::new("rename-playlist"))
.frame(dialog().inner_margin(20))
                    .show(ctx, |ui| {
                        ui.set_width(320_f32.min((ctx.screen_rect().width() - 48.).max(180.)));
                        label(ui, "Переименовать плейлист", 20., true, ink());
                        ui.add_space(12.);
                        let input = ui.add(
                            TextEdit::singleline(&mut rename.draft)
                                .desired_width(f32::INFINITY)
                                .hint_text("Название"),
                        );
                        if !ctx.memory(|m| m.has_focus(input.id))
                            && !ctx.memory(|m| m.focused().is_some())
                        {
                            input.request_focus();
                        }
                        ui.add_space(12.);
                        ui.horizontal(|ui| {
                            if secondary(ui, "Отмена") {
                                action = Some(false);
                            }
                            let valid = !rename.draft.trim().is_empty()
                                && rename.draft.trim() != rename.original;
                            if ui.add_enabled_ui(valid, |ui| primary(ui, "Сохранить")).inner
                                || (valid
                                    && input.lost_focus()
                                    && ctx.input(|i| i.key_pressed(Key::Enter)))
                            {
                                action = Some(true);
                            }
                        });
                    });
                match action {
                    Some(true) => self.rename_playlist(rename.owner, rename.kind, rename.original, rename.draft),
                    Some(false) => {}
                    None if !modal.should_close() => {
                        self.view.catalog_actions.rename = Some(rename)
                    }
                    _ => {}
                }
            }
        }
        if let Some(confirm) = self.view.catalog_actions.playlist_confirmation.take() {
            if confirm.owner == self.uid {
                let question = match confirm.change {
                    PlaylistChange::Visibility(true) => "Сделать плейлист публичным?",
                    PlaylistChange::Visibility(false) => "Сделать плейлист личным?",
                    PlaylistChange::Clear => "Удалить все треки из плейлиста?",
                    PlaylistChange::Delete => "Удалить плейлист?",
                };
                let mut action = None;
                let modal = Modal::new(Id::new("playlist-confirmation"))
.frame(dialog().inner_margin(20))
                    .show(ctx, |ui| {
                        label(ui, question, 18., true, ink());
                        note(ui, &confirm.title);
                        ui.add_space(10.);
                        ui.horizontal(|ui| {
                            if secondary(ui, "Отмена") {
                                action = Some(false);
                            }
                            if primary(ui, "Подтвердить") {
                                action = Some(true);
                            }
                        });
                    });
                match action {
                    Some(true) => self.change_owned_playlist(confirm),
                    None if !modal.should_close() => {
                        self.view.catalog_actions.playlist_confirmation = Some(confirm)
                    }
                    _ => {}
                }
            }
        }
        let Some(trailer) = &self.view.catalog_actions.trailer else {
            return;
        };
        let title = trailer.title.clone();
        let page = trailer.page.clone();
        let tracks = trailer.tracks.clone();
        let mut close = false;
        let mut full = false;
        let mut play = None;
        let modal = Modal::new(Id::new("catalog-trailer"))
.frame(dialog().inner_margin(20))
            .show(ctx, |ui| {
                ui.set_width(500_f32.min((ctx.screen_rect().width() - 48.).max(180.)));
                ui.horizontal(|ui| {
                    label(ui, format!("Фрагменты: {title}"), 18., true, ink());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        close = icon(ui, X, "Закрыть", ink_dim());
                    });
                });
                ui.add_space(8.);
                ScrollArea::vertical()
                    .max_height(ctx.screen_rect().height() * 0.55)
                    .show(ui, |ui| {
                        for (index, t) in tracks.iter().enumerate() {
                            ui.horizontal(|ui| {
                                let current = self.preview_active() && self.player.index == index;
                                if icon(
                                    ui,
                                    if current && self.playing() {
                                        PAUSE_FILL
                                    } else {
                                        PLAY_FILL
                                    },
                                    "Слушать фрагмент",
                                    if current { self.accent() } else { ink_dim() },
                                ) {
                                    play = Some(index);
                                }
                                self.cover(ui, t.cover_url.as_deref(), 38., false);
                                ui.vertical(|ui| {
                                    label(ui, &t.title, 13., true, ink());
                                    label(ui, artist(t), 12., false, ink_dim());
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let liked =
                                        self.liked.contains(crate::music::rating_key(&t.id));
                                    if self.uid > 0
                                        && icon(
                                            ui,
                                            if liked { HEART_FILL } else { HEART },
                                            "Мне нравится",
                                            if liked { self.accent() } else { ink_dim() },
                                        )
                                    {
                                        self.rate_item(t, false);
                                    }
                                    label(
                                        ui,
                                        clock(t.preview_duration_ms.unwrap_or(0)),
                                        11.,
                                        false,
                                        ink_dim(),
                                    );
                                });
                            });
                        }
                    });
                if !self.error.is_empty() {
                    ui.label(RichText::new(&self.error).color(danger()));
                }
                ui.add_space(8.);
                full = primary(ui, "Слушать полностью");
            });
        if close || modal.should_close() || full {
            self.close_catalog_preview();
        }
        if full {
            match page {
                Page::Playlist(owner, kind) => self.play_playlist(owner, kind),
                Page::Artist(id) => self.play_artist(&id, false),
                Page::Album(_) if self.page == page => self.start(0),
                _ => {}
            };
        } else if !close && !modal.should_close() {
            if let Some(index) = play {
                if self.preview_active() && self.player.index == index {
                    self.toggle();
                } else {
                    self.start_catalog_preview(index);
                }
            }
        }
    }
}

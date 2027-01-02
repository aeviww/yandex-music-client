pub(crate) mod studio;
mod theme_catalog;
pub(crate) use theme_catalog::take_draft;
pub(crate) mod site_dialog;
pub(crate) use theme_catalog::ThemeCatalog;
mod playlist_upload;
pub(crate) use playlist_upload::PlaylistUpload;
mod share_dialog;
mod replacement_dialog;
pub(crate) use replacement_dialog::ReplacementDialog;
pub(crate) use share_dialog::ShareDialog;
mod export;
mod update_dialog;
mod artwork_viewer;
mod artist_details;
use artist_details::artist_wave_button;
mod catalog_pages;
mod catalog_actions;
mod discord_settings;
mod integrations;
mod invites;
mod library_search;
mod loading;
mod lyrics;
mod mini;
mod panels;
mod pins;
mod playback;
mod player_bar;
mod queue_drawer;
mod queues;
mod room_chat;
mod settings;
mod shell;
mod shelves;
mod social;
mod stats;
mod theme;
mod toasts;
pub(crate) use toasts::{Notices, Tone};
mod track_edit;
pub(crate) use track_edit::TrackEdit;
mod track_list;
mod wave_home;

pub(crate) use artwork_viewer::ArtworkViewer;
pub(crate) use catalog_actions::CatalogActions;
pub(crate) use library_search::{LibraryFilters, LibraryIndex};
pub(crate) use lyrics::LyricsStyle;
pub(crate) use pins::CatalogPins;
pub use theme::style;
pub(crate) use theme::{ThemePalette, DEFAULT_THEME};

use super::*;
use music::{artist, clock};
use panels::mini_button;
use theme::*;

impl App {
    fn draw(&mut self, ctx: &Context) {
        while let Ok(f) = self.rx.try_recv() {
            f(self)
        }
        self.apply_track_pins();
        self.update_tray(ctx);
        self.update_together();
        self.update_discord(ctx);
        #[cfg(windows)]
        let capturing_global = self.capture_global_key(ctx);
        #[cfg(not(windows))]
        let capturing_global = false;
        self.prepare_studio(ctx);
        self.sync_scale(ctx);
        // These screens sit on artwork, where only light text on dark works.
        let on_artwork = self.view.full_size.is_some() || self.page == Page::Lyrics;
        let palette = self.prefs.palette();
        apply_theme(
            ctx,
            if on_artwork && palette.is_light() && !self.login {
                DEFAULT_THEME.palette
            } else {
                palette
            },
            self.prefs.accent,
        );
        if self.view.font != self.prefs.app_font
            || self.view.lyric_font != self.prefs.text.custom
            || self.view.app_font_file != self.prefs.app_font_file
        {
            self.view.font = self.prefs.app_font;
            self.view.lyric_font = self.prefs.text.custom.clone();
            self.view
                .app_font_file
                .clone_from(&self.prefs.app_font_file);
            install_fonts(
                ctx,
                self.view.font,
                &self.view.app_font_file,
                &self.view.lyric_font,
            );
        }
        if self.page != Page::Lyrics || self.view.full_size.is_some() {
            self.view.artwork = Default::default();
            self.view.lyrics_options = false;
        }
        resize_window(ctx);
        self.tick_stats(ctx);
        let duration = if self.prefs.motion { 0.15 } else { 0.0 };
        if ctx.style().animation_time != duration {
            ctx.style_mut(|s| s.animation_time = duration)
        }

        if self.login {
            self.welcome(ctx);
            return;
        }
        if !self.preview_active() { self.tick_ai(); }
        self.tick_playback_session(ctx);
        self.trim_trailing_silence();
        if self.player.sink.as_ref().is_some_and(|s| s.empty()) {
            let stream_error = self
                .player
                .stream_status
                .take()
                .and_then(|state| state.take_error());
            if stream_error.is_none() {
                self.wave_end_feedback(true);
            }
            self.player.sink = None;
            self.player.position_bias = 0;
            if let Some(error) = stream_error {
                self.error = error;
            } else if self.preview_active() {
                self.preview_next();
            } else if self.prefs.autoplay && !self.together.guest() {
                self.next(true)
            }
        }
        if self.playing() {
            self.preload_next();
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        if !self.preview_active() { self.sync_device_queue(); }
        if !capturing_global && self.view.full_size.is_none() && self.page != Page::Settings
            && ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Comma)) {
            self.open(Page::Settings, "Настройки");
            self.view.section = 0;
        }
        if self.prefs.shortcuts
            && !capturing_global
            && !self.view.create
            && !self.view.replacements.open
            && !self.view.upload.open
            && !self.view.share.open
            && !self.catalog_dialog_open()
            && self.view.artwork_viewer.is_none()
            && !self.view.artist_details_open
            && !ctx
                .memory(|m| m.focused())
                .is_some_and(|id| TextEdit::load_state(ctx, id).is_some())
        {
            self.shortcuts(ctx);
        }
        if ctx.input(|i| i.viewport().minimized.unwrap_or(false)) {
            return;
        }
        if self.view.full_size.is_none()
            && ctx.screen_rect().width() < 600.
            && ctx.input(|i| !i.viewport().minimized.unwrap_or(false))
        {
            ctx.request_repaint_after(Duration::from_millis(40));
            return;
        }
        if self.view.full_size.is_some() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.switch_mini(ctx)
            } else {
                self.mini(ctx)
            }
            return;
        }
        if self.preview_theme(ctx) { return; }
        if !capturing_global
            && !self.view.replacements.open
            && !self.view.upload.open
            && ctx.input(|i| i.key_pressed(Key::Escape))
            && !ctx.memory(|memory| memory.any_popup_open())
            && !self.view.create
            && !self.view.share.open
            && !self.catalog_dialog_open()
            && self.view.artwork_viewer.is_none()
            && !self.view.artist_details_open
        {
            if self.view.drawer && !matches!(self.page, Page::Settings | Page::Lyrics) {
                if !self.view.queue_filter.is_empty(){
                    self.view.queue_filter.clear();
                    ctx.data_mut(|d| d.remove::<usize>(Id::new("queue-drawer-active")));
                } else {
                    self.view.drawer = false;
                }
                return;
            }
            if self.view.fullscreen && !self.view.lyrics_options {
                self.fullscreen();
                return;
            }
            if self.page == Page::Lyrics && self.view.lyrics_options {
                self.view.lyrics_options = false;
                self.save_prefs();
                return;
            }
            if self.page == Page::Settings {
                self.close_settings();
                return;
            }
            if let Some((page, title, q)) = self.back.pop() {
                self.query = q;
                self.load(page, &title)
            }
        }
        if self.page == Page::Settings {
            self.settings(ctx);
            return;
        }
        if self.page == Page::Lyrics {
            self.lyrics_screen(ctx);
            return;
        }
        self.player_bar(ctx);
        self.sidebar(ctx);
        self.header(ctx);
        self.overlays(ctx);
        CentralPanel::default().frame(panel()).show(ctx, |ui| {
            self.studio.wallpaper(ui, &self.prefs);
            let page = self.page.clone();
            let scroll_revision = if matches!(
                page,
                Page::Playlist(..)
                    | Page::Mix(_)
                    | Page::Artist(_)
                    | Page::ArtistTracks(_)
                    | Page::ArtistAlbums(_)
            ) {
                0
            } else {
                self.rev
            };
            let playlist = match page {
                Page::Playlist(owner, kind) if !self.loading && self.filter.is_empty() && self.error.is_empty() =>
                    Some((self.uid, owner, kind)),
                _ => None,
            };
            let rev = self.rev;
            let mut scroll = ScrollArea::vertical()
                .id_salt(("main", self.uid, page, scroll_revision, playlist.is_some()))
                .auto_shrink([false, false]);
            if let Some(key) = playlist {
                if self.view.playlist_scroll_rev != Some(rev) {
                    let offset = self.view.playlist_offsets.get(&key).copied().unwrap_or_default();
                    scroll = scroll.vertical_scroll_offset(offset);
                    self.view.playlist_scroll_rev = Some(rev);
                }
            }
            let output = scroll.show(ui, |ui| {
                    egui::Frame::new()
                        .inner_margin(Margin::symmetric(self.prefs.padding as i8, 25))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            let fade = self.transition(0.18);
                            ui.multiply_opacity(fade);
                            ui.add_space((1. - fade) * 5.);
                            if self.page == Page::Home && ui.available_width() > 1160. {
                                ui.horizontal_top(|ui| {
                                    ui.add_space((ui.available_width() - 1160.) / 2.);
                                    ui.allocate_ui_with_layout(
                                        vec2(1160., 0.),
                                        Layout::top_down(Align::Min),
                                        |ui| self.content(ui),
                                    );
                                });
                            } else {
                                self.content(ui);
                            }
                        });
                });
            if let Some(key) = playlist {
                self.view.playlist_offsets.insert(key, output.state.offset.y);
            }
        });
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        #[cfg(windows)]
        self.tray.bind_window(_frame);
        #[cfg(windows)]
        self.sync_keys();
        self.ducking.sync(&self.prefs.ducking, &self.meter);
        self.draw(ctx);
        self.together_dock(ctx);
        self.room_chat(ctx);
        self.incoming_invites(ctx);
        self.catalog_dialogs(ctx);
        self.track_edit_dialog(ctx);
        self.export_dialog(ctx);
        self.share_dialog(ctx);
        self.playlist_upload_dialog(ctx);
        self.replacement_dialog(ctx);
        self.artist_details(ctx);
        self.artwork_viewer(ctx);
        let waiting = analytics::available() && self.prefs.analytics.consent.is_none();
        self.analytics_ui(ctx);
        if self.native_window && !waiting {
            self.update_dialog(ctx);
        }
        self.tick_social(ctx);
        self.tick_invites(ctx);
        let free = !waiting && self.web_login.is_none() && !self.updates.show
            && self.prefs.updates.automatic.is_some();
        self.social_ui(ctx, free);
        self.web_login_ui(ctx);
        if self.web_login.is_none() { self.theme_install_ui(ctx); }
        self.toasts(ctx);
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.capture_playback_session();
        self.leave_together();
        if let Err(error) = self.try_save_prefs() {
            eprintln!("Не удалось сохранить настройки: {error}");
        }
        crate::disk::flush();
    }
}

fn resize_window(ctx: &Context) {
    if ctx.input(|i| i.viewport().maximized.unwrap_or_default()) {
        return;
    }
    let Some(point) = ctx.pointer_hover_pos() else {
        return;
    };
    let r = ctx.screen_rect().shrink(5.);
    use egui::ResizeDirection::*;
    let direction = match (
        point.x < r.left(),
        point.x > r.right(),
        point.y < r.top(),
        point.y > r.bottom(),
    ) {
        (true, _, true, _) => NorthWest,
        (true, _, _, true) => SouthWest,
        (_, true, true, _) => NorthEast,
        (_, true, _, true) => SouthEast,
        (true, _, _, _) => West,
        (_, true, _, _) => East,
        (_, _, true, _) => North,
        (_, _, _, true) => South,
        _ => return,
    };
    ctx.set_cursor_icon(match direction {
        East | West => CursorIcon::ResizeHorizontal,
        North | South => CursorIcon::ResizeVertical,
        NorthWest | SouthEast => CursorIcon::ResizeNwSe,
        _ => CursorIcon::ResizeNeSw,
    });
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction))
    }
}

impl App {
    pub(crate) fn account_display_name(&self) -> &str {
        let custom = self.prefs.custom_name.trim();
        if self.uid == 0 {
            &self.name
        } else if !custom.is_empty() {
            custom
        } else if self.prefs.hide_account {
            "Аккаунт"
        } else {
            self.site_person().map_or(&self.name, |person| &person.name)
        }
    }

    fn paint_account_avatar(&mut self, ui: &Ui, rect: Rect, name: &str) {
        let picture = if !self.prefs.hide_avatar && self.uid > 0 {
            let music = self.avatar.clone();
            let site = self.site_person().and_then(|person| person.avatar_url.clone());
            music.as_deref().and_then(|url| self.art(url)).or_else(|| {
                site.as_deref().filter(|url| Some(*url) != music.as_deref()).and_then(|url| self.art(url))
            })
        } else {
            None
        };
        self.paint_avatar_texture(ui, rect, picture, name);
    }

    fn paint_avatar(&mut self, ui: &Ui, rect: Rect, url: Option<&str>, name: &str) {
        let picture = url.and_then(|url| self.art(url));
        self.paint_avatar_texture(ui, rect, picture, name);
    }

    fn paint_avatar_texture(&self, ui: &Ui, rect: Rect, picture: Option<TextureId>, name: &str) {
        let size = rect.width();
        if let Some(id) = picture {
            Image::new((id, rect.size())).corner_radius(size / 2.).paint_at(ui, rect);
            return;
        }
        let a = self.accent();
        ui.painter().circle_filled(rect.center(), size / 2., blend(surface(), a, 0.22));
        let letter: String = name.trim_start_matches('@').chars().next().into_iter().flat_map(char::to_uppercase).collect();
        let (text, face) = if letter.is_empty() { (USER.to_owned(), font(size * 0.55, false)) } else { (letter, font(size * 0.46, true)) };
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, face, blend(ink(), a, 0.55));
    }

    fn analytics_ui(&mut self, ctx: &Context) {
        if !self.native_window { return; }
        if analytics::available() && self.prefs.analytics.consent.is_none() {
            let mut choice = None;
            Modal::new(Id::new("analytics-consent"))
.frame(dialog().inner_margin(24)).show(ctx, |ui| {
                ui.set_width(420_f32.min((ctx.screen_rect().width() - 70.).max(200.)));
                label(ui, "Делиться статистикой?", 20., true, ink());
                ui.add_space(10.);
                note(ui, "Анонимная статистика показывает, сколько людей пользуется mashiro и какими возможностями. Это необязательно: без неё всё работает так же.");
                ui.add_space(8.);
                note(ui, "На analytics.aevi.lol уйдут запуск, начало воспроизведения, «Моя волна» и открытие текста песни, каждое один раз за запуск, версия приложения и случайный номер установки. Названия треков, логин и токены не передаются.");
                ui.add_space(8.);
                note(ui, "Выбор можно изменить в настройках, в разделе «Приватность».");
                ui.add_space(18.);
                ui.horizontal_wrapped(|ui| {
                    if secondary(ui, "Не делиться") { choice = Some(false); }
                    if secondary(ui, "Делиться") { choice = Some(true); }
                });
            });
            if let Some(enabled) = choice {
                if self.analytics.set_consent(&mut self.prefs.analytics, enabled) {
                    self.save_prefs();
                }
            }
        }
        let playing = self.playing();
        let wave = self.player.wave.is_some();
        let lyrics = self.page == Page::Lyrics;
        if self.analytics.tick(&mut self.prefs.analytics, playing, wave, lyrics) {
            self.save_prefs();
        }
    }
}

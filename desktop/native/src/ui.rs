mod appearance;
mod artwork_viewer;
mod artist_details;
mod catalog_pages;
mod catalog_actions;
mod discord_settings;
mod integrations;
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
mod settings;
mod shell;
mod shelves;
mod stats;
mod theme;
mod track_list;
mod wave_home;

pub(crate) use artwork_viewer::ArtworkViewer;
pub(crate) use catalog_actions::CatalogActions;
pub(crate) use library_search::{LibraryFilters, LibraryIndex};
pub(crate) use lyrics::LyricsStyle;
pub(crate) use pins::CatalogPins;
pub use theme::style;
pub(crate) use theme::ThemePalette;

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
        apply_theme(ctx, &self.prefs.theme, self.prefs.custom_palette);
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
        if self.prefs.shortcuts
            && !capturing_global
            && !self.view.create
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
        if !capturing_global
            && ctx.input(|i| i.key_pressed(Key::Escape))
            && !ctx.memory(|memory| memory.any_popup_open())
            && !self.view.create
            && !self.catalog_dialog_open()
            && self.view.artwork_viewer.is_none()
            && !self.view.artist_details_open
        {
            if self.view.drawer && !matches!(self.page, Page::Settings | Page::Lyrics) {
                self.view.drawer = false;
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
            let page = self.page.clone();
            let scroll_revision = if matches!(
                page,
                Page::Playlist(..)
                    | Page::Artist(_)
                    | Page::ArtistTracks(_)
                    | Page::ArtistAlbums(_)
            ) {
                0
            } else {
                self.rev
            };
            ScrollArea::vertical()
                .id_salt(("main", page, scroll_revision))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    panel()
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
        });
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        #[cfg(windows)]
        self.tray.bind_window(_frame);
        #[cfg(windows)]
        self.sync_keys();
        self.draw(ctx);
        self.together_dock(ctx);
        self.catalog_dialogs(ctx);
        self.artist_details(ctx);
        self.artwork_viewer(ctx);
        self.analytics_ui(ctx);
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.capture_playback_session();
        self.leave_together();
        self.save_prefs()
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
        if self.prefs.hide_account && self.uid > 0 {
            "Аккаунт"
        } else {
            &self.name
        }
    }

    fn analytics_ui(&mut self, ctx: &Context) {
        if !self.native_window { return; }
        if analytics::available() && self.prefs.analytics.consent.is_none() {
            let mut choice = None;
            Modal::new(Id::new("analytics-consent")).frame(
                egui::Frame::new()
                    .fill(surface())
                    .stroke(Stroke::new(1.0_f32, divider()))
                    .corner_radius(16.)
                    .inner_margin(24)
            ).show(ctx, |ui| {
                ui.set_width(420_f32.min((ctx.screen_rect().width() - 70.).max(200.)));
                label(ui, "Поможешь развитию Mashiro?", 21., true, ink());
                ui.add_space(10.);
                ui.label("мне очень приятно видеть, сколько людей пользуются mashiro. эти цифры мотивируют меня продолжать работу над приложением :)");
                ui.add_space(8.);
                ui.label("если согласишься, приложение отправит на analytics.aevi.lol только анонимные события: запуск, начало воспроизведения, моя волна и открытие текстов (по одному за запуск), версию Native и случайный ID установки.");
                ui.label("никаких названий треков, плейлистов, логина, токенов или других данных аккаунта. ID хранится локально и удаляется при отключении статистики.");
                ui.add_space(10.);
                ui.label("это необязательно, все функции работают и без статистики. выбор можно изменить в настройках.");
                ui.add_space(10.);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Не отправлять").clicked() { choice = Some(false); }
                    if ui.button("Включить аналитику").clicked() { choice = Some(true); }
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

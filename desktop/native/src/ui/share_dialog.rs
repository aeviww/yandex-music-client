use super::*;
use crate::share::Mode;
use std::time::Instant;

#[derive(Default)]
pub(crate) struct ShareDialog {
    pub(super) open: bool,
    track: TrackDto,
    mode: Mode,
    remember: bool,
    advanced: bool,
    busy: bool,
    link: Option<String>,
    error: String,
    server: String,
    token: String,
    copied_until: Option<Instant>,
}

impl App {
    pub(super) fn begin_share(&mut self, track: TrackDto) {
        if self.view.share.busy {
            return;
        }
        let settings = &self.prefs.share;
        let mode = if settings.enabled {
            settings.mode
        } else {
            Mode::Yandex
        };
        self.view.share = ShareDialog {
            open: true,
            track,
            server: settings.server.clone(),
            mode: if mode == Mode::Ask { Mode::Mp3 } else { mode },
            ..Default::default()
        };
        if mode != Mode::Ask {
            self.submit_share();
        }
    }

    fn copy_share_link(&mut self, link: String) {
        self.ctx.copy_text(link);
        let delay = Duration::from_secs(2);
        self.view.share.copied_until = Some(Instant::now() + delay);
        self.ctx.request_repaint_after(delay);
    }

    fn submit_share(&mut self) {
        let d = &mut self.view.share;
        if d.busy {
            return;
        }
        d.error.clear();
        if d.mode == Mode::Mp3 {
            if let Err(e) = self.prefs.share.configure(&d.server, &d.token) {
                d.error = e;
                d.advanced = true;
                return;
            }
            d.token.clear();
        }
        if d.remember {
            self.prefs.share.mode = d.mode;
        }
        let track = d.track.clone();
        let mode = d.mode;
        d.open = false;
        self.save_prefs();
        if mode == Mode::Yandex {
            self.copy_share_link(share::track_url(&track));
            return;
        }
        let api = self.api.clone();
        let settings = self.prefs.share.clone();
        self.view.share.busy = true;
        self.mutation(
            "Публикация MP3",
            |app| app.view.share.busy = false,
            async move { share::publish(&api, &track, settings).await },
            |app, result| {
                app.view.share.busy = false;
                app.view.share.open = true;
                match result {
                    Ok(link) => {
                        app.copy_share_link(link.clone());
                        app.view.share.link = Some(link);
                    }
                    Err(e) => {
                        app.view.share.error = e;
                        app.view.share.advanced = true;
                    }
                }
            },
        );
    }

    pub(super) fn share_settings(&mut self, ui: &mut Ui, a: Color32) {
        let mut saved = false;
        let prefs = &mut self.prefs.share;
        let dialog = &mut self.view.share;
        if dialog.server.is_empty() && !ui.ctx().wants_keyboard_input() {
            dialog.server = prefs.server.clone();
        }
        ui.add_enabled_ui(!dialog.busy, |ui| {
            settings::row(ui, "Публикация MP3", "", |ui| {
                settings::switch(ui, &mut prefs.enabled, a)
            });
            if !prefs.enabled {
                return;
            }
            heading(ui, "При нажатии «Поделиться»");
            ui.horizontal_wrapped(|ui| {
                for (mode, title) in [
                    (Mode::Ask, "Спрашивать"),
                    (Mode::Yandex, "Копировать ссылку"),
                    (Mode::Mp3, "Загружать MP3"),
                ] {
                    if pill(ui, title, prefs.mode == mode) {
                        prefs.mode = mode;
                    }
                }
            });
            ui.add_space(16.);
            server_fields(ui, dialog, prefs);
            ui.add_space(12.);
            ui.horizontal(|ui| {
                if btn(ui, "Сохранить", 130., 36., a, accent_text(a), 14.).clicked() {
                    match prefs.configure(&dialog.server, &dialog.token) {
                        Ok(()) => {
                            saved = true;
                            dialog.token.clear();
                            dialog.server = prefs.server.clone();
                            dialog.error.clear();
                        }
                        Err(e) => dialog.error = e,
                    }
                }
                if pill(ui, "Сбросить сервер", false) {
                    match prefs.reset() {
                        Ok(()) => {
                            saved = true;
                            dialog.token.clear();
                            dialog.server = prefs.server.clone();
                            dialog.error.clear();
                        }
                        Err(e) => dialog.error = e,
                    }
                }
            });
            if !dialog.error.is_empty() {
                ui.colored_label(Color32::LIGHT_RED, &dialog.error);
            }
        });
        if saved {
            self.save_prefs();
        }
    }

    pub(super) fn share_dialog(&mut self, ctx: &Context) {
        let d = &self.view.share;
        let copied = d.copied_until.is_some_and(|t| t > Instant::now());
        if !d.open {
            if copied || d.busy {
                Area::new(Id::new("share-status"))
                    .anchor(Align2::CENTER_BOTTOM, [0., -105.])
                    .order(Order::Foreground)
                    .show(ctx, |ui| {
                        egui::Frame::popup(ui.style())
                            .fill(surface())
                            .show(ui, |ui| {
                                label(
                                    ui,
                                    if d.busy {
                                        "Готовим ссылку на MP3…"
                                    } else {
                                        "Ссылка скопирована"
                                    },
                                    14.,
                                    true,
                                    ink(),
                                );
                            });
                    });
            }
            return;
        }
        let frame = egui::Frame::new()
            .fill(surface())
            .corner_radius(18.)
            .inner_margin(22)
            .stroke((1., divider()));
        let response = Modal::new(Id::new("share-track"))
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_width((ctx.screen_rect().width() - 72.).clamp(280., 426.));
                ui.set_max_height((ctx.screen_rect().height() - 80.).max(100.));
                ScrollArea::vertical().show(ui, |ui| self.share_content(ui, copied));
            });
        if response.should_close() {
            self.view.share.open = false;
        }
        if !self.view.share.open {
            self.view.share.token.clear();
        }
    }

    fn share_content(&mut self, ui: &mut Ui, copied: bool) {
        let a = self.accent();
        let track = self.view.share.track.clone();
        ui.horizontal(|ui| {
            self.cover(ui, track.cover_url.as_deref(), 52., false);
            ui.allocate_ui_with_layout(
                vec2(ui.available_width() - 40., 50.),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.add_space(6.);
                    label(ui, &track.title, 16., true, ink());
                    label(ui, artist(&track), 13., false, ink_dim());
                },
            );
            if icon(ui, X, "Закрыть", ink_dim()) {
                self.view.share.open = false;
            }
        });
        ui.add_space(16.);
        if let Some(link) = self.view.share.link.clone() {
            label(
                ui,
                if copied {
                    "Ссылка скопирована"
                } else {
                    "Ссылка на MP3"
                },
                15.,
                true,
                ink(),
            );
            ui.add_space(8.);
            ui.add(
                Label::new(RichText::new(&link).color(a))
                    .wrap()
                    .selectable(true),
            );
            ui.add_space(14.);
            ui.horizontal_wrapped(|ui| {
                if btn(ui, "Скопировать", 142., 37., a, accent_text(a), 14.).clicked() {
                    self.copy_share_link(link.clone());
                }
                if pill(ui, "Открыть", false) {
                    let _ = webbrowser::open(&link);
                }
                if pill(ui, "Готово", false) {
                    self.view.share.open = false;
                }
            });
            return;
        }
        label(ui, "Как поделиться?", 19., true, ink());
        ui.add_space(12.);
        let d = &mut self.view.share;
        for (mode, title) in [
            (Mode::Yandex, "Ссылка Яндекс Музыки"),
            (Mode::Mp3, "MP3 на сервере"),
        ] {
            let selected = d.mode == mode;
            let fill = if selected {
                blend(surface(), a, 0.12)
            } else {
                surface_hover()
            };
            let color = if selected { a } else { ink() };
            let name = if selected {
                format!("{CHECK}   {title}")
            } else {
                title.into()
            };
            if btn(ui, &name, ui.available_width(), 42., fill, color, 14.).clicked() {
                d.mode = mode;
                d.error.clear();
            }
            ui.add_space(6.);
        }
        ui.horizontal(|ui| {
            settings::switch(ui, &mut d.remember, a);
            label(ui, "Запомнить мой выбор", 13., false, ink());
        });
        ui.add_space(12.);
        if d.mode == Mode::Mp3 && d.advanced {
            server_fields(ui, d, &self.prefs.share);
            ui.add_space(10.);
        }
        if !d.error.is_empty() {
            ui.colored_label(Color32::LIGHT_RED, &d.error);
        }
        let submit = ui
            .horizontal_wrapped(|ui| {
                let title = if d.mode == Mode::Yandex {
                    "Скопировать ссылку"
                } else {
                    "Создать ссылку"
                };
                let submit = btn(ui, title, 192., 38., a, accent_text(a), 14.).clicked();
                if d.mode == Mode::Mp3 && pill(ui, "Сервер", d.advanced) {
                    d.advanced ^= true;
                }
                submit
            })
            .inner;
        if submit {
            self.submit_share();
        }
    }
}

fn server_fields(ui: &mut Ui, d: &mut ShareDialog, prefs: &share::Settings) {
    label(ui, "Адрес сервера", 13., true, ink_dim());
    if field(
        ui,
        &mut d.server,
        share::DEFAULT_SERVER,
        ui.available_width(),
        false,
    )
    .changed()
    {
        d.token.clear();
    }
    ui.add_space(8.);
    label(ui, "Ключ доступа", 13., true, ink_dim());
    let hint = if prefs.custom_key && prefs.server == d.server {
        "Ключ сохранён"
    } else if d.server == share::DEFAULT_SERVER {
        "Встроенный ключ"
    } else {
        "Введи ключ"
    };
    field(ui, &mut d.token, hint, ui.available_width(), true);
}

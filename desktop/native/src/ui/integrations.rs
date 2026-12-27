use super::settings::{row, switch};
use super::*;
use crate::together::relay::keys;

impl App {
    pub(super) fn together_settings(&mut self, ui: &mut Ui) {
        let accent = self.accent();
        let was_enabled = self.prefs.together.enabled;
        row(
            ui,
            "Совместное прослушивание",
            "Открывать комнаты и подключаться к другим участникам.",
            |ui| {
                switch(ui, &mut self.prefs.together.enabled, accent);
            },
        );
        if was_enabled != self.prefs.together.enabled {
            if !self.prefs.together.enabled {
                self.leave_together();
            }
            self.save_prefs();
        }
        if !self.prefs.together.enabled {
            return;
        }

        let active = self.together.active();
        let mut start = None;
        ui.add_space(8.);
        ui.add_enabled_ui(!active, |ui| {
            let p = &mut self.prefs.together;
            row(
                ui,
                "Имя в комнате",
                "Так тебя увидят остальные участники.",
                |ui| {
                    let width = ui.available_width().clamp(125., 248.);
                    input(ui, &mut p.nick, "Имя аккаунта", vec2(width, 34.), false);
                },
            );
            row(
                ui,
                "Как подключаемся",
                "Через локальную сеть или через релей.",
                |ui| {
                    if pill(ui, "Через сервер", p.relay) {
                        p.relay = true;
                    }
                    if pill(ui, "Локально", !p.relay) {
                        p.relay = false;
                    }
                },
            );
            ui.add_space(12.);
            if p.relay {
                row(
                    ui,
                    "Сервер",
                    "Адрес релея для создания комнаты и входа по коду.",
                    |ui| {
                        let width = ui.available_width().clamp(125., 248.);
                        input(ui, &mut p.server, "relay.aevi.lol", vec2(width, 34.), false);
                    },
                );
                row(
                    ui,
                    "Короткий код",
                    "Использовать короткий код при создании комнаты.",
                    |ui| {
                        switch(ui, &mut self.together.short_code, accent);
                    },
                );
            } else {
                row(
                    ui,
                    "Порт хоста",
                    "Подключение для участников доверенной локальной сети.",
                    |ui| {
                        ui.add(DragValue::new(&mut p.port).range(1..=u16::MAX));
                    },
                );
            }
            ui.add_space(12.);
            if !active {
                ui.horizontal_wrapped(|ui| {
                    if btn(
                        ui,
                        "Создать комнату",
                        132.,
                        34.,
                        accent,
                        accent_text(accent),
                        12.,
                    )
                    .clicked()
                    {
                        start = Some(true);
                    }
                });
                heading(ui, "Присоединиться к комнате");
                ui.horizontal_wrapped(|ui| {
                    let (value, hint) = if p.relay {
                        (&mut self.together.invite, "Код от ведущего")
                    } else {
                        (&mut p.address, "192.168.1.10:7331")
                    };
                    let width = (ui.available_width() - 115.).clamp(110., 360.);
                    input(ui, value, hint, vec2(width, 34.), p.relay);
                    if ui
                        .add_enabled(
                            !value.trim().is_empty(),
                            Button::new("Подключиться").min_size(vec2(102., 34.)),
                        )
                        .clicked()
                    {
                        start = Some(false);
                    }
                });
            }
        });
        if let Some(host) = start {
            self.start_together(host);
        }
        if self.prefs.together.relay {
            let was_sharing = self.prefs.together.share_local_mp3;
            row(
                ui,
                "Передача локальных MP3",
                "Участники смогут запросить MP3 из папки «Локальная музыка», если трек у них недоступен.",
                |ui| { switch(ui, &mut self.prefs.together.share_local_mp3, accent); },
            );
            if was_sharing != self.prefs.together.share_local_mp3 {
                self.save_prefs();
            }
        }
        if self.prefs.together.relay && !active {
            self.together_identity_settings(ui);
        }
        if let Some(room) = self.together.room() {
            ui.add_space(8.);
            if room.connected {
                heading(
                    ui,
                    if room.is_host {
                        "Ты ведёшь комнату"
                    } else {
                        "Ты в комнате"
                    },
                );
                if let Some(ping) = room.ping.filter(|ping| *ping != 0) {
                    ui.label(RichText::new(format!("{ping} мс")).color(DIM));
                }
                let invite = room.invite.unwrap_or(room.address);
                if room.is_host
                    && !invite.is_empty()
                    && ui.button("Скопировать приглашение").clicked()
                {
                    ui.ctx().copy_text(invite);
                }
                if self.together.mp3.downloading() {
                    ui.label(RichText::new("Загружаем MP3 комнаты…").color(DIM));
                }
                if let Some(status) = self.fallback_status() {
                    ui.label(RichText::new(status).color(DIM));
                }
                if let Some(error) = &self.together.mp3.error {
                    ui.add(Label::new(RichText::new(error).color(Color32::LIGHT_RED)).wrap());
                }
                let mut handoff = None;
                for peer in room.peers {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(peer.nick);
                        if peer.id == room.host {
                            ui.label(RichText::new("Ведущий").color(DIM));
                        } else if self.together.waiting(peer.id) {
                            ui.label(RichText::new("Загружает трек…").color(DIM));
                        }
                        if room.is_host
                            && peer.id != room.self_id
                            && !self.together.handoff_pending
                            && ui.button("Передать управление").clicked()
                        {
                            handoff = Some(peer.id);
                        }
                    });
                }
                if let Some(peer) = handoff {
                    self.handoff_together(peer);
                }
            } else {
                ui.label("Подключение к комнате…");
            }
            if ui
                .button(if room.connected {
                    "Выйти из комнаты"
                } else {
                    "Отмена"
                })
                .clicked()
            {
                self.leave_together();
            }
        }
        if let Some(error) = &self.together.error {
            ui.add(Label::new(RichText::new(error).color(Color32::LIGHT_RED)).wrap());
        }
        if !self.together.logs.is_empty() {
            ui.collapsing("Журнал подключения", |ui| {
                ScrollArea::vertical()
                    .id_salt("room-log")
                    .max_height(156.)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for line in &self.together.logs {
                            ui.add(Label::new(RichText::new(line).color(DIM)).wrap());
                        }
                    });
            });
        }
    }

    fn together_identity_settings(&mut self, ui: &mut Ui) {
        ui.collapsing("Сид-фраза для сервера", |ui| {
            if !self.together.identity_checked {
                self.together.identity_checked = true;
                self.identity_task(|| {
                    keys::load().and_then(|phrase| {
                        phrase
                            .map(|phrase| keys::public(&phrase))
                            .transpose()
                            .map(|public| (public, None))
                    })
                });
            }
            if let Some(id) = &self.together.identity {
                ui.add(Label::new(format!("Ключ аккаунта · {id}")).truncate())
                    .on_hover_text(id);
            } else {
                ui.label(
                    RichText::new(
                        "Создай или введи сид-фразу. Она хранится в системном хранилище.",
                    )
                    .color(DIM),
                );
            }
            ui.add_enabled_ui(!self.together.identity_busy, |ui| {
                let width = ui.available_width().min(440.);
                field(ui, &mut self.together.seed_input, "Сид-фраза", width, true);
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(
                            !self.together.seed_input.trim().is_empty(),
                            Button::new("Сохранить фразу"),
                        )
                        .clicked()
                    {
                        let input = std::mem::take(&mut self.together.seed_input);
                        self.identity_task(move || {
                            let phrase = keys::save(&input)?;
                            Ok((Some(keys::public(&phrase)?), None))
                        });
                    }
                    if self.together.identity.is_none() && ui.button("Создать фразу").clicked()
                    {
                        self.identity_task(|| {
                            let phrase = keys::create(12)?;
                            Ok((Some(keys::public(&phrase)?), Some(phrase)))
                        });
                    }
                    if self.together.identity.is_some() {
                        if self.together.seed_reveal.is_some() {
                            if ui.button("Скрыть фразу").clicked() {
                                self.together.seed_reveal = None;
                            }
                        } else if ui.button("Показать фразу").clicked() {
                            self.identity_task(|| {
                                let phrase = keys::load()?;
                                let public = phrase.as_deref().map(keys::public).transpose()?;
                                Ok((public, phrase))
                            });
                        }
                        if ui.button("Забыть сохранённую фразу").clicked() {
                            self.together.confirm_forget = true;
                        }
                    }
                });
            });
            if let Some(phrase) = &self.together.seed_reveal {
                ui.add(Label::new(phrase).wrap());
            }
            if self.together.confirm_forget {
                ui.label("Удалить сид-фразу из системного хранилища этого устройства?");
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Удалить фразу").clicked() {
                        self.together.confirm_forget = false;
                        self.identity_task(|| keys::forget().map(|()| (None, None)));
                    }
                    if ui.button("Отмена").clicked() {
                        self.together.confirm_forget = false;
                    }
                });
            }
        });
    }

    fn identity_task(
        &mut self,
        work: impl FnOnce() -> Result<(Option<String>, Option<String>), String> + Send + 'static,
    ) {
        if self.together.identity_busy {
            return;
        }
        self.together.identity_busy = true;
        self.together.error = None;
        self.task(
            async move {
                tokio::task::spawn_blocking(work)
                    .await
                    .map_err(|e| e.to_string())?
            },
            |app, result| {
                app.together.identity_busy = false;
                match result {
                    Ok((id, phrase)) => {
                        app.together.identity = id;
                        if app.page == Page::Settings && app.view.section == 13 {
                            app.together.seed_reveal = phrase;
                        }
                    }
                    Err(error) => app.together.error = Some(error),
                }
            },
        );
    }
}

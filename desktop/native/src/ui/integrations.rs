use super::settings::{row, settings_card, switch};
use super::*;
use crate::together::relay::keys;

fn room_title(room: &crate::together::RoomInfo) -> String {
    if room.is_host {
        "Вы хостите комнату".into()
    } else {
        room.peers
            .iter()
            .find(|peer| peer.id == room.host)
            .map_or_else(
                || "Вы слушаете комнату".into(),
                |host| format!("Вы слушаете с {}", host.nick),
            )
    }
}

impl App {
    pub(super) fn together_dock(&mut self, ctx: &Context) {
        if self.login || !self.prefs.together.show_dock || self.page == Page::Settings {
            return;
        }
        let Some(room) = self.together.room().filter(|room| room.connected) else {
            return;
        };
        let (_, hide, settings) = self.paint_room_dock(ctx, &room);
        if hide {
            self.prefs.together.show_dock = false;
            self.save_prefs();
        }
        if settings {
            self.open(Page::Settings, "Настройки");
            self.view.section = 13;
        }
    }

    pub(super) fn paint_room_dock(
        &mut self,
        ctx: &Context,
        room: &crate::together::RoomInfo,
    ) -> (Rect, bool, bool) {
        let mini = self.view.full_size.is_some();
        let bottom = if mini || self.page == Page::Lyrics {
            10.
        } else {
            self.prefs.design().layout.player.height.map_or(self.prefs.player_height, f32::from) + 12.
        };
        let screen = ctx.screen_rect();
        let title = room_title(room);
        let width = if mini { 216. } else { 270. };
        let area_id = Id::new(("together-room-dock", mini));
        let mut settings = false;
        let mut hide = false;
        let mut chat = false;
        let chat_title = room_chat::chat_title(room, self.together.chat.unread).filter(|_| !mini);
        let area = egui::Area::new(area_id)
            .order(egui::Order::Foreground)
            .default_pos(pos2(screen.left() + 12., screen.bottom() - bottom - 46.))
            .movable(true)
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_width(width);
                egui::Frame::new()
                    .fill(surface())
                    .stroke(Stroke::new(1_f32, divider()))
                    .corner_radius(studio::corners().cards)
                    .inner_margin(egui::Margin::symmetric(8, 5))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.;
                            ui.add(Label::new(
                                RichText::new(DOTS_SIX_VERTICAL)
                                    .font(font(16., false))
                                    .color(ink_muted()),
                            ))
                            .on_hover_cursor(CursorIcon::Grab)
                            .on_hover_text("Перетащить плашку");
                            let (dot, _) = ui.allocate_exact_size(vec2(12., 22.), Sense::hover());
                            ui.painter().circle_filled(dot.center(), 3., self.accent());
                            let title_width = (ui.available_width() - if chat_title.is_some() { 132. } else { 70. }).max(40.);
                            if ui
                                .add_sized(
                                    vec2(title_width, 29.),
                                    Label::new(RichText::new(&title).font(font(12., true)))
                                        .truncate()
                                        .sense(Sense::click()),
                                )
                                .on_hover_text(&title)
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .clicked()
                            {
                                self.view.room_dock_expanded ^= true;
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                hide = btn(ui, X, 24., 26., Color32::TRANSPARENT, ink_dim(), 14.)
                                    .on_hover_text("Скрыть плашку")
                                    .clicked();
                                if btn(
                                    ui,
                                    if self.view.room_dock_expanded {
                                        MINUS
                                    } else {
                                        CARET_RIGHT
                                    },
                                    22.,
                                    26.,
                                    Color32::TRANSPARENT,
                                    ink_dim(),
                                    13.,
                                )
                                .on_hover_text("Участники комнаты")
                                .clicked()
                                {
                                    self.view.room_dock_expanded ^= true;
                                }
                                if let Some(title) = &chat_title {
                                    let color = if self.together.chat.unread > 0 { self.accent() } else { ink_dim() };
                                    chat = btn(ui, title, 58., 26., Color32::TRANSPARENT, color, 12.)
                                        .on_hover_text("Открыть или закрыть чат")
                                        .clicked();
                                }
                            });
                        });
                        if self.view.room_dock_expanded {
                            line(ui);
                            ui.add_space(4.);
                            ScrollArea::vertical()
                                .id_salt("dock-peers")
                                .max_height(90.)
                                .show(ui, |ui| {
                                    for peer in &room.peers {
                                        ui.horizontal(|ui| {
                                            label(ui, &peer.nick, 12., true, ink());
                                            if peer.id == room.host {
                                                label(ui, "Ведущий", 11., false, ink_dim());
                                            }
                                        });
                                    }
                                });
                            if !mini && ui.link("Настройки комнаты").clicked() {
                                settings = true;
                            }
                        }
                    });
            });
        if chat {
            self.toggle_chat();
        }
        (area.response.rect, hide, settings)
    }

    fn active_room_card(&mut self, ui: &mut Ui, room: &crate::together::RoomInfo) {
        let accent = self.accent();
        let mut handoff = None;
        let mut leave = false;
        let mut chat = false;
        let chat_title = room_chat::chat_title(room, self.together.chat.unread);
        settings_card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let (badge, _) = ui.allocate_exact_size(vec2(30., 30.), Sense::hover());
                ui.painter()
                    .rect_filled(badge, 8., accent.gamma_multiply(0.14));
                ui.painter().text(
                    badge.center(),
                    Align2::CENTER_CENTER,
                    USERS_THREE,
                    font(17., false),
                    accent,
                );
                ui.vertical(|ui| {
                    label(ui, room_title(room), 16., true, ink());
                    let count = room.peers.len();
                    let detail = match room.ping.filter(|ping| *ping != 0) {
                        Some(ping) => format!("{count} в комнате  ·  {ping} мс"),
                        None => format!("{count} в комнате"),
                    };
                    label(ui, detail, 12., false, ink_dim());
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if outline_button(ui, "Выйти", 68.) {
                        leave = true;
                    }
                    if let Some(title) = &chat_title {
                        chat = outline_button(ui, title, 78.);
                    }
                    if room.is_host {
                        let invite = room.invite.as_deref().unwrap_or(&room.address);
                        if !invite.is_empty()
                            && outline_button(ui, &format!("{LINK_SIMPLE}  Приглашение"), 132.)
                        {
                            ui.ctx().copy_text(invite.to_owned());
                        }
                    }
                });
            });
            ui.add_space(9.);
            line(ui);
            ui.add_space(5.);
            for peer in &room.peers {
                let filled = self.together.waiting(peer.id);
                ui.horizontal(|ui| {
                    let (avatar, _) = ui.allocate_exact_size(Vec2::splat(30.), Sense::hover());
                    let picture = peer.account.as_ref().and_then(|person| person.avatar.as_deref());
                    self.paint_avatar(ui, avatar, picture, &peer.nick);
                    ui.vertical(|ui| {
                        if peer.id != room.host && !filled {
                            ui.add_space(6.);
                        }
                        ui.spacing_mut().item_spacing.y = 2.;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.;
                            label(ui, &peer.nick, 13., true, ink());
                            if let Some(person) = &peer.account {
                                ui.add(Label::new(RichText::new(CHECK).font(font(11., false)).color(accent)))
                                    .on_hover_text("Аккаунт mashiro. Подпись сайта проверена на этом компьютере.");
                                let at = format!("@{}", person.handle);
                                if at != peer.nick {
                                    label(ui, at, 12., false, ink_dim());
                                }
                            }
                        });
                        if peer.id == room.host {
                            label(ui, "Ведущий", 11., false, accent);
                        } else if filled {
                            label(ui, "Загружает трек…", 11., false, ink_dim());
                        }
                    });
                    if room.is_host && peer.id != room.self_id && !self.together.handoff_pending {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if pill(ui, "Передать управление", false) {
                                handoff = Some(peer.id);
                            }
                        });
                    }
                });
            }
            if room.invite.is_some() && chat_title.is_none() {
                ui.add_space(5.);
                note(ui, "Чат доступен тем, кто вошёл в комнату с аккаунтом mashiro.");
            }
            if self.together.mp3.downloading() {
                ui.add_space(5.);
                label(ui, "Загружаем MP3 комнаты…", 12., false, ink_dim());
            }
            if let Some(status) = self.fallback_status() {
                ui.label(RichText::new(status).size(12.).color(ink_dim()));
            }
            if let Some(error) = &self.together.mp3.error {
                ui.add(Label::new(RichText::new(error).size(12.).color(danger())).wrap());
            }
        });
        if let Some(peer) = handoff {
            self.handoff_together(peer);
        }
        if chat {
            self.toggle_chat();
        }
        if leave {
            self.leave_together();
        }
    }

    pub(super) fn together_settings(&mut self, ui: &mut Ui) {
        let accent = self.accent();
        let was_enabled = self.prefs.together.enabled;
        settings_card(ui, |ui| {
            row(
                ui,
                if was_enabled {
                    "Совместное прослушивание"
                } else {
                    "Совместное прослушивание выключено"
                },
                "Локальная сеть, VPN или сервер-ретранслятор.",
                |ui| {
                    if was_enabled {
                        switch(ui, &mut self.prefs.together.enabled, accent);
                    } else if pill(ui, "Включить", false) {
                        self.prefs.together.enabled = true;
                    }
                },
            );
        });
        if was_enabled != self.prefs.together.enabled {
            if !self.prefs.together.enabled {
                self.leave_together();
            }
            self.save_prefs();
        }
        self.invite_settings(ui);
        if !self.prefs.together.enabled {
            return;
        }

        let active = self.together.active();
        let mut start = None;
        ui.add_space(8.);
        if let Some(room) = self.together.room() {
            if room.connected {
                self.active_room_card(ui, &room);
                self.invite_friends(ui, &room);
            } else {
                settings_card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        label(ui, "Подключаемся к комнате…", 13., true, ink());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if pill(ui, "Отмена", false) {
                                self.leave_together();
                            }
                        });
                    });
                });
            }
        }
        if !active {
            let person = self.site_person().cloned();
            let signed_in = self.uid > 0;
            let with_account = self.prefs.together.relay && self.prefs.together.account && person.is_some();
            let mut link = false;
            if self.prefs.together.relay {
                match &person {
                    Some(person) => settings_card(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (rect, _) = ui.allocate_exact_size(Vec2::splat(40.), Sense::hover());
                            self.paint_account_avatar(ui, rect, &person.name);
                            ui.add_space(4.);
                            ui.vertical(|ui| {
                                ui.add_space(2.);
                                ui.spacing_mut().item_spacing.y = 1.;
                                label(ui, &person.name, 14., true, ink());
                                label(ui, if with_account { "Входишь с аккаунтом mashiro" } else { "Входишь без аккаунта, под именем ниже" }, 12.5, false, ink_dim());
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                switch(ui, &mut self.prefs.together.account, accent)
                            });
                        });
                    }),
                    None => row(ui, "Аккаунт mashiro", "Имя и аватар с сайта вместо сид-фразы. Без него всё работает как раньше.", |ui| {
                        ui.add_enabled_ui(signed_in, |ui| link = pill(ui, "Связать", false));
                    }),
                }
                ui.add_space(8.);
            }
            if link {
                self.ask_social();
                if let Some(draft) = &mut self.social.draft {
                    draft.account = true;
                }
            }
            let p = &mut self.prefs.together;
            settings_card(ui, |ui| {
                if !with_account {
                    row(
                        ui,
                        "Имя в комнате",
                        "Так вас увидят остальные участники.",
                        |ui| {
                            let width = ui.available_width().clamp(125., 248.);
                            input(ui, &mut p.nick, "Имя аккаунта", vec2(width, 34.), false);
                        },
                    );
                }
                row(
                    ui,
                    "Как подключаемся",
                    "Через локальную сеть или через релей.",
                    |ui| {
                        ui.horizontal(|ui| {
                            if pill(ui, "Локально", !p.relay) {
                                p.relay = false;
                            }
                            if pill(ui, "Через сервер", p.relay) {
                                p.relay = true;
                            }
                        });
                    },
                );
            });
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
            settings_card(ui, |ui| {
                heading(
                    ui,
                    if p.relay {
                        "Комната через сервер"
                    } else {
                        "Создать комнату"
                    },
                );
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
            });
            ui.add_space(8.);
            settings_card(ui, |ui| {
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
            });
        }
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
        ui.add_space(12.);
        let before = self.prefs.together.show_dock;
        row(
            ui,
            "Плашка комнаты поверх окна",
            "Показывать состояние комнаты и список участников.",
            |ui| switch(ui, &mut self.prefs.together.show_dock, accent),
        );
        if before != self.prefs.together.show_dock {
            self.save_prefs();
        }
        if let Some(error) = &self.together.error {
            ui.add(Label::new(RichText::new(error).color(danger())).wrap());
        }
        if !self.together.logs.is_empty() {
            ui.collapsing("Журнал подключения", |ui| {
                ScrollArea::vertical()
                    .id_salt("room-log")
                    .max_height(156.)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for line in &self.together.logs {
                            ui.add(Label::new(RichText::new(line).color(ink_dim())).wrap());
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
                    .color(ink_dim()),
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
                    if self.together.identity.is_none() && pill(ui, "Создать фразу", false)
                    {
                        self.identity_task(|| {
                            let phrase = keys::create(12)?;
                            Ok((Some(keys::public(&phrase)?), Some(phrase)))
                        });
                    }
                    if self.together.identity.is_some() {
                        if self.together.seed_reveal.is_some() {
                            if pill(ui, "Скрыть фразу", false) {
                                self.together.seed_reveal = None;
                            }
                        } else if pill(ui, "Показать фразу", false) {
                            self.identity_task(|| {
                                let phrase = keys::load()?;
                                let public = phrase.as_deref().map(keys::public).transpose()?;
                                Ok((public, phrase))
                            });
                        }
                        if pill(ui, "Забыть сохранённую фразу", false) {
                            self.together.confirm_forget = true;
                        }
                    }
                });
            });
            if let Some(phrase) = &self.together.seed_reveal {
                ui.add(Label::new(phrase).wrap());
            }
            if self.together.confirm_forget {
                note(ui, "Удалить сид-фразу из системного хранилища этого устройства?");
                ui.horizontal_wrapped(|ui| {
                    if destructive(ui, "Удалить фразу") {
                        self.together.confirm_forget = false;
                        self.identity_task(|| keys::forget().map(|()| (None, None)));
                    }
                    if pill(ui, "Отмена", false) {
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

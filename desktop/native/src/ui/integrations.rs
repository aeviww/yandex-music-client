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
            self.prefs.design().layout.player.height.map_or(self.prefs.player_height, f32::from) + 20.
        };
        let screen = ctx.screen_rect();
        let width = if mini { 216. } else { 292. };
        let (mut settings, mut hide, mut chat) = (false, false, false);
        let chat_title = room_chat::chat_title(room, self.together.chat.unread).filter(|_| !mini);
        let area = egui::Area::new(Id::new(("together-room-dock", mini)))
            .order(egui::Order::Foreground)
            .pivot(Align2::LEFT_BOTTOM)
            .default_pos(pos2(screen.left() + 12., screen.bottom() - bottom))
            .default_size(vec2(width, 52.))
            .movable(true)
            .constrain(true)
            .show(ctx, |ui| {
                ui.style_mut().interaction.selectable_labels = false;
                egui::Frame::new()
                    .fill(blend(surface(), raised(), 0.55))
                    .stroke(Stroke::new(1_f32, divider()))
                    .corner_radius(studio::corners().cards)
                    .shadow(shadow())
                    .inner_margin(8)
                    .show(ui, |ui| {
                        ui.set_width(width - 18.);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.;
                            let chat_width = if self.together.chat.unread > 0 { 64. } else { 44. };
                            let buttons = 28. + if chat_title.is_some() { chat_width + 4. } else { 0. };
                            self.dock_header(ui, room, ui.available_width() - buttons);
                            if let Some(title) = &chat_title {
                                let (fill, color) = if self.together.chat.unread > 0 {
                                    (self.accent().gamma_multiply(0.16), self.accent())
                                } else {
                                    (Color32::TRANSPARENT, ink_dim())
                                };
                                chat = btn(ui, title, chat_width, 28., fill, color, 12.5)
                                    .on_hover_text("Открыть или закрыть чат")
                                    .clicked();
                            }
                            hide = btn(ui, X, 26., 28., Color32::TRANSPARENT, ink_dim(), 13.)
                                .on_hover_text("Скрыть плашку")
                                .clicked();
                        });
                        if self.view.room_dock_expanded {
                            ui.add_space(6.);
                            line(ui);
                            ui.add_space(6.);
                            ScrollArea::vertical()
                                .id_salt("dock-peers")
                                .max_height(150.)
                                .show(ui, |ui| self.dock_peers(ui, room));
                            if !mini {
                                ui.add_space(6.);
                                settings = btn(ui, "Настройки комнаты", ui.available_width(), 30., raised(), ink_dim(), 12.5)
                                    .clicked();
                            }
                        }
                    });
            });
        if area.response.dragged() {
            ctx.set_cursor_icon(CursorIcon::Grabbing);
        }
        if chat {
            self.toggle_chat();
        }
        (area.response.rect, hide, settings)
    }

    fn dock_header(&mut self, ui: &mut Ui, room: &crate::together::RoomInfo, width: f32) {
        let (rect, response) = ui.allocate_exact_size(vec2(width, 34.), Sense::click());
        let host = room.peers.iter().find(|peer| peer.id == room.host);
        let (title, role) = match host.filter(|_| !room.is_host) {
            Some(host) => (host.nick.as_str(), "ведёт · "),
            None => ("Ваша комната", ""),
        };
        let detail = format!("{role}{} в комнате", room.peers.len());
        let accent = self.accent();
        let painter = ui.painter();
        let badge = Rect::from_min_size(rect.min, Vec2::splat(34.));
        painter.rect_filled(badge, 10., accent.gamma_multiply(0.16));
        painter.text(badge.center(), Align2::CENTER_CENTER, USERS_THREE, font(18., false), accent);
        let left = badge.right() + 10.;
        let place = |text: &str, size: f32, heavy: bool, color: Color32, y: f32| {
            let mut job = egui::text::LayoutJob::simple(text.to_owned(), font(size, heavy), color, rect.right() - left - 20.);
            job.wrap.max_rows = 1;
            job.wrap.break_anywhere = true;
            let galley = painter.layout_job(job);
            let end = left + galley.size().x;
            painter.galley(pos2(left, rect.center().y + y - galley.size().y / 2.), galley, color);
            end
        };
        let end = place(title, 13., true, ink(), -8.);
        place(&detail, 11.5, false, ink_dim(), 9.);
        let open = ui.ctx().animate_bool(response.id.with("open"), self.view.room_dock_expanded);
        let turn = egui::emath::Rot2::from_angle(open * std::f32::consts::FRAC_PI_2);
        let center = pos2(end + 11., rect.center().y - 7.5);
        let caret = [vec2(-1.5, -3.5), vec2(2., 0.), vec2(-1.5, 3.5)].map(|point| center + turn * point);
        let color = if response.hovered() { ink() } else { ink_dim() };
        painter.line(caret.to_vec(), Stroke::new(1.5_f32, color));
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, format!("{title}, {detail}")));
        if response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text("Нажми, чтобы увидеть участников. Потяни, чтобы переместить.")
            .clicked()
        {
            self.view.room_dock_expanded ^= true;
        }
    }

    fn dock_peers(&mut self, ui: &mut Ui, room: &crate::together::RoomInfo) {
        for peer in &room.peers {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.;
                let (avatar, _) = ui.allocate_exact_size(Vec2::splat(24.), Sense::hover());
                let picture = peer.account.as_ref().and_then(|person| person.avatar.as_deref());
                self.paint_avatar(ui, avatar, picture, &peer.nick);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if peer.id == room.host {
                        label(ui, "Ведущий", 11.5, false, self.accent());
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        label(ui, &peer.nick, 12.5, true, ink());
                    });
                });
            });
        }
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

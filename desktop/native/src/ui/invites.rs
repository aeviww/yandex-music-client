use super::settings::{row, settings_card, switch};
use super::*;
use crate::together::{invites::Friend, RoomInfo};

const HOUR: u32 = 60;
const DAY: u32 = 24 * HOUR;
const VISIBLE: usize = 3;

enum Answer {
    Accept,
    Dismiss,
    Mute(Option<u32>),
    Pause,
    Disable,
}

fn quiet_item(ui: &mut Ui, text: &str) -> bool {
    let clicked = ui.button(text).clicked();
    if clicked {
        ui.close_menu();
    }
    clicked
}

impl App {
    pub(super) fn incoming_invites(&mut self, ctx: &Context) {
        if self.login || self.view.full_size.is_some() || self.invites.incoming.is_empty() {
            return;
        }
        let own_server = crate::together::relay::commands::clean_address(&self.prefs.together.server).ok();
        let screen = ctx.screen_rect();
        let width = 340_f32.min(screen.width() - 24.);
        let mut top = screen.top() + 62.;
        let mut answer = None;
        let invites: Vec<_> = self.invites.incoming.iter().take(VISIBLE).cloned().collect();
        for invite in invites {
            let area = Area::new(Id::new(("room-invite", &invite.id)))
                .order(Order::Foreground)
                .fixed_pos(pos2(screen.right() - width - 12., top))
                .show(ctx, |ui| {
                    egui::Frame::new()
                        .fill(blend(surface(), raised(), 0.55))
                        .stroke(Stroke::new(1_f32, divider()))
                        .corner_radius(studio::corners().cards)
                        .shadow(shadow())
                        .inner_margin(12)
                        .show(ui, |ui| {
                            ui.set_width(width - 26.);
                            ui.horizontal(|ui| {
                                let (avatar, _) = ui.allocate_exact_size(Vec2::splat(38.), Sense::hover());
                                self.paint_avatar(ui, avatar, invite.sender.avatar_url.as_deref(), &invite.sender.name);
                                ui.add_space(2.);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.;
                                    label(ui, &invite.sender.name, 14., true, ink());
                                    label(ui, "Зовёт слушать музыку вместе", 12.5, false, ink_dim());
                                    if own_server.as_ref() != Some(&invite.server) {
                                        label(ui, format!("Другой сервер: {}", invite.host()), 12., false, ink_dim());
                                    }
                                });
                            });
                            ui.add_space(10.);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.;
                                let text = if self.together.active() { "Перейти" } else { "Войти" };
                                if primary(ui, text) {
                                    answer = Some((invite.id.clone(), Answer::Accept));
                                }
                                if secondary(ui, "Не сейчас") {
                                    answer = Some((invite.id.clone(), Answer::Dismiss));
                                }
                                tool_menu(ui, SPEAKER_SLASH, "Заглушить", 224., |ui| {
                                    let mut choose = |ui: &mut Ui, text: &str, choice| {
                                        if quiet_item(ui, text) {
                                            answer = Some((invite.id.clone(), choice));
                                        }
                                    };
                                    label(ui, &invite.sender.name, 12., false, ink_dim());
                                    choose(ui, "Заглушить на час", Answer::Mute(Some(HOUR)));
                                    choose(ui, "Заглушить на сутки", Answer::Mute(Some(DAY)));
                                    choose(ui, "Заглушить навсегда", Answer::Mute(None));
                                    ui.separator();
                                    label(ui, "Все друзья", 12., false, ink_dim());
                                    choose(ui, "Не беспокоить час", Answer::Pause);
                                    choose(ui, "Выключить приглашения", Answer::Disable);
                                });
                            });
                        });
                });
            top = area.response.rect.bottom() + 8.;
        }
        let Some((id, answer)) = answer else { return };
        let handle = self
            .invites
            .incoming
            .iter()
            .find(|invite| invite.id == id)
            .map(|invite| invite.sender.handle.clone());
        match answer {
            Answer::Accept => {
                self.accept_invite(&id);
                self.open(Page::Settings, "Настройки");
                self.open_section(13);
            }
            Answer::Dismiss => self.dismiss_invite(&id),
            Answer::Mute(minutes) => {
                if let Some(handle) = handle {
                    self.mute_friend(&handle, minutes);
                }
            }
            Answer::Pause => self.pause_invites(HOUR),
            Answer::Disable => self.set_invites_enabled(false),
        }
    }

    pub(super) fn invite_friends(&mut self, ui: &mut Ui, room: &RoomInfo) {
        if !room.is_host || room.invite.is_none() || self.site_person().is_none() {
            return;
        }
        self.refresh_friends();
        let present = |friend: &Friend| {
            room.peers
                .iter()
                .any(|peer| peer.account.as_ref().is_some_and(|person| person.handle == friend.handle))
        };
        let friends: Option<Vec<_>> = self
            .invites
            .friends
            .as_ref()
            .map(|friends| friends.iter().filter(|friend| !present(friend)).cloned().collect());
        let mut chosen = None;
        ui.add_space(8.);
        settings_card(ui, |ui| {
            label(ui, "Пригласить друзей", 15., true, ink());
            ui.add_space(6.);
            let Some(friends) = friends else {
                note(ui, "Загружаем друзей с сайта…");
                return;
            };
            if friends.is_empty() {
                note(ui, "Здесь будут друзья с сайта, которых ещё нет в комнате.");
                ui.add_space(6.);
                if pill(ui, "Найти друзей", false) {
                    let _ = webbrowser::open(&format!("{}/friends", crate::web_login::site_origin()));
                }
                return;
            }
            ScrollArea::vertical().id_salt("invite-friends").max_height(260.).show(ui, |ui| {
                for friend in &friends {
                    ui.horizontal(|ui| {
                        let (avatar, _) = ui.allocate_exact_size(Vec2::splat(30.), Sense::hover());
                        self.paint_avatar(ui, avatar, friend.avatar_url.as_deref(), &friend.name);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if !friend.reachable() {
                                label(ui, "Не принимает приглашения", 12., false, ink_dim());
                            } else if self.invites.sent(&friend.handle) {
                                label(ui, "Отправлено", 12.5, false, ink_dim());
                            } else if pill(ui, "Пригласить", false) {
                                chosen = Some(friend.clone());
                            }
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                label(ui, &friend.name, 13., true, ink());
                                if friend.online {
                                    label(ui, "в сети", 12., false, success());
                                }
                            });
                        });
                    });
                }
            });
        });
        if let Some(friend) = chosen {
            self.send_room_invite(&friend);
        }
    }

    pub(super) fn invite_settings(&mut self, ui: &mut Ui) {
        if self.site_person().is_none() {
            return;
        }
        let accent = self.accent();
        let mut enabled = self.prefs.together.invites;
        ui.add_space(8.);
        row(
            ui,
            "Приглашения от друзей",
            "Показывать, когда друг с сайта зовёт в комнату. Код комнаты зашифрован, сайт его не видит.",
            |ui| switch(ui, &mut enabled, accent),
        );
        if enabled != self.prefs.together.invites {
            self.set_invites_enabled(enabled);
        }
        if !enabled {
            return;
        }
        let paused = self.invites.paused_until();
        let description = paused
            .as_ref()
            .map_or("Друзья не узнают, что уведомления приостановлены.".to_owned(), |until| format!("Приглашения скрыты до {until}."));
        let mut pause = None;
        row(ui, "Не беспокоить", &description, |ui| {
            if paused.is_some() {
                if pill(ui, "Включить снова", false) {
                    pause = Some(0);
                }
                return;
            }
            for (text, minutes) in [("Сутки", DAY), ("8 часов", 8 * HOUR), ("Час", HOUR)] {
                if pill(ui, text, false) {
                    pause = Some(minutes);
                }
            }
        });
        if let Some(minutes) = pause {
            self.pause_invites(minutes);
        }
        let mut restored = None;
        for muted in &self.invites.muted {
            let detail = muted
                .until()
                .map_or("Приглашения заглушены.".to_owned(), |until| format!("Приглашения заглушены до {until}."));
            row(ui, &muted.name, &detail, |ui| {
                if pill(ui, "Вернуть", false) {
                    restored = Some(muted.handle.clone());
                }
            });
        }
        if let Some(handle) = restored {
            self.unmute_friend(&handle);
        }
    }
}

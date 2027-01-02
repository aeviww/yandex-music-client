//! Questions about the profile on the site and its settings.
use super::*;
use crate::social::Kind;
use crate::web_login::site_origin;

fn host() -> &'static str {
    site_origin().split_once("://").map_or(site_origin(), |(_, host)| host)
}

fn dialog_width(ctx: &Context) -> f32 {
    (ctx.screen_rect().width() - 84.).clamp(270., 480.)
}

const ACCOUNT: (&str, &str) = (
    "Показывать профиль сайта",
    "Имя и аватар с сайта в приложении. В «Слушать вместе» их увидят участники комнаты.",
);

impl App {
    /// Asks once per Yandex account. `free` means no other question is on the screen.
    pub(super) fn social_ui(&mut self, ctx: &Context, free: bool) {
        if !self.native_window || !free || self.login {
            return;
        }
        let Some(consent) = self.social_consent() else { return };
        if self.social.offer_link {
            let choice = site_dialog::show(self, ctx, "offer-site-link", Some("Открыть сайт"), |ui| {
                label(ui, "Связать приложение и сайт?", 21., true, ink());
                ui.add_space(8.);
                note(ui, "После привязки можно будет входить на сайт через mashiro.");
            });
            if choice != site_dialog::Choice::Wait {
                self.social.offer_link = false;
            }
            if choice == site_dialog::Choice::Accept {
                self.open_site_pairing("/?connect=app");
            }
            return;
        }
        if self.social.draft.is_none() && !consent.answered {
            self.social.draft = Some(consent.clone());
        }
        if self.social.draft.is_some() {
            self.social_consent_dialog(ctx, consent.answered);
        } else if let Some(&kind) = self.social.asked.first() {
            self.social_request_dialog(ctx, kind);
        }
    }

    fn social_consent_dialog(&mut self, ctx: &Context, answered: bool) {
        let Some(mut draft) = self.social.draft.take() else { return };
        let a = self.accent();
        let linked = self.bound_site_token().is_some();
        let (mut save, mut close) = (false, false);
        let modal = Modal::new(Id::new("social-consent")).frame(dialog().inner_margin(24)).show(ctx, |ui| {
            ui.set_width(dialog_width(ctx));
            label(ui, "Профиль на сайте", 21., true, ink());
            ui.add_space(8.);
            note(ui, &format!("На {} можно вести страницу с музыкой и видеть, что слушают друзья. Выбери, что mashiro может туда отправлять. Без разрешения не уйдёт ничего, и профиль останется приватным.", host()));
            ui.add_space(14.);
            ui.add_enabled_ui(linked, |ui| ScrollArea::vertical().max_height((ctx.screen_rect().height() - 380.).max(150.)).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.;
                settings::row(ui, ACCOUNT.0, ACCOUNT.1, |ui| settings::switch(ui, &mut draft.account, a));
                for kind in Kind::ALL {
                    let mut on = draft.get(kind);
                    settings::row(ui, kind.title(), kind.description(), |ui| settings::switch(ui, &mut on, a));
                    draft.set(kind, on);
                }
            }));
            ui.add_space(12.);
            note(ui, "Собранное сначала видишь только ты. Показать его друзьям или всем можно на сайте, отдельно для каждого пункта. Если выключить пункт, его данные удалятся с сервера. Названия локальных файлов не отправляются.");
            ui.add_space(6.);
            note(ui, "Привязка подтверждается одноразовым кодом в браузере. Токен Яндекс Музыки не передаётся на сайт.");
            ui.add_space(18.);
            ui.horizontal_wrapped(|ui| {
                let any = draft.connected();
                if !linked {
                    if primary(ui, "Связать приложение и сайт") && self.open_site_pairing("/?connect=app") {
                        draft = Default::default();
                        save = true;
                    }
                    if secondary(ui, if answered { "Отмена" } else { "Ничего не отправлять" }) {
                        if answered {
                            close = true;
                        } else {
                            draft = Default::default();
                            save = true;
                        }
                    }
                } else if answered {
                    save = primary(ui, "Сохранить");
                    close = secondary(ui, "Отмена");
                } else {
                    ui.add_enabled_ui(any, |ui| save = primary(ui, "Разрешить выбранное"));
                    if secondary(ui, "Ничего не отправлять") {
                        draft = Default::default();
                        save = true;
                    }
                }
            });
        });
        // The first question needs an answer: closing it by accident must not count as one.
        if save {
            self.set_social_consent(draft);
        } else if !(answered && (close || modal.should_close())) {
            self.social.draft = Some(draft);
        }
    }

    fn social_request_dialog(&mut self, ctx: &Context, kind: Kind) {
        let mut answer = None;
        Modal::new(Id::new("social-request")).frame(dialog().inner_margin(24)).show(ctx, |ui| {
            ui.set_width(dialog_width(ctx).min(420.));
            label(ui, "Разрешить отправку?", 20., true, ink());
            ui.add_space(10.);
            note(ui, &format!("На {} в твоём профиле включён пункт «{}». Этот компьютер пока такое не отправляет.", host(), kind.title()));
            ui.add_space(8.);
            note(ui, kind.description());
            ui.add_space(18.);
            ui.horizontal_wrapped(|ui| {
                if primary(ui, "Разрешить") {
                    answer = Some(true);
                }
                if secondary(ui, "Не отправлять") {
                    answer = Some(false);
                }
            });
        });
        let Some(allowed) = answer else { return };
        self.social.asked.retain(|asked| *asked != kind);
        if allowed {
            if let Some(mut consent) = self.social_consent() {
                consent.set(kind, true);
                self.set_social_consent(consent);
            }
        } else {
            self.refuse_social(kind);
        }
    }

    pub(super) fn social_settings(&mut self, ui: &mut Ui) {
        heading(ui, "Профиль на сайте");
        let Some(before) = self.social_consent() else {
            note(ui, "Войди в аккаунт Яндекса, чтобы вести профиль на сайте mashiro.");
            return;
        };
        let a = self.accent();
        let mut consent = before.clone();
        let mut disconnect = false;
        let linked = self.bound_site_token().is_some() && before.connected();
        let can_sign_in = self.site_login_token().is_some();
        let description = if can_sign_in { "Приложение привязано." }
            else if linked { "Привяжите заново, чтобы включить вход на сайт через приложение." }
            else { "Войдите на сайт в браузере и подтвердите привязку одноразовым кодом." };
        settings::row(ui, "Связь с сайтом", description, |ui| {
            ui.horizontal_wrapped(|ui| {
                if self.social.linking {
                    ui.spinner();
                    ui.label("Привязываем приложение…");
                    return;
                }
                if pill(ui, if can_sign_in { "Сменить профиль" } else if linked { "Привязать заново" } else { "Связать приложение и сайт" }, false) {
                    self.open_site_pairing("/?connect=app");
                }
                if (linked || before.connected()) && pill(ui, "Отвязать", false) {
                    disconnect = true;
                }
            });
        });
        if let Some(person) = self.site_person().cloned() {
            settings::settings_card(ui, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(40.), Sense::hover());
                    self.paint_account_avatar(ui, rect, &person.name);
                    ui.add_space(4.);
                    ui.vertical(|ui| {
                        ui.add_space(2.);
                        ui.spacing_mut().item_spacing.y = 1.;
                        label(ui, &person.name, 14., true, ink());
                        label(ui, format!("@{}", person.handle), 12.5, false, ink_dim());
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if pill(ui, "Открыть страницу", false) {
                            let _ = webbrowser::open(&format!("{}/profile", site_origin()));
                        }
                    });
                });
            });
            ui.add_space(4.);
        }
        ui.add_enabled_ui(linked, |ui| {
            settings::row(ui, ACCOUNT.0, ACCOUNT.1, |ui| settings::switch(ui, &mut consent.account, a));
            for kind in Kind::ALL {
                let mut on = consent.get(kind);
                settings::row(ui, kind.title(), kind.description(), |ui| settings::switch(ui, &mut on, a));
                consent.set(kind, on);
            }
        });
        if consent.any() {
            settings::row(ui, "Невидимка", "Ничего не отправлять, пока mashiro не закроют.", |ui| {
                settings::switch(ui, &mut self.social.hidden, a)
            });
        }
        settings::row(ui, "Кто это видит", "По умолчанию только ты. Друзей и доступ настраивают на сайте.", |ui| {
            if pill(ui, "Настроить на сайте", false) {
                let _ = webbrowser::open(&format!("{}/settings", site_origin()));
            }
        });
        if !self.social.message.is_empty() {
            note(ui, &self.social.message);
        }
        note(ui, "Если выключить пункт, его данные удалятся с сервера. Названия локальных файлов не отправляются.");
        if disconnect {
            self.disconnect_site();
        } else if consent != before {
            self.set_social_consent(consent);
        }
    }
}

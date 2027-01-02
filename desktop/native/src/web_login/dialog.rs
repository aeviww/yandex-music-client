use super::{approval::{approve, connect, preview}, site_origin, Stage};
use crate::ui::site_dialog::{self, Choice};
use crate::App;
use eframe::egui::Context;
use std::time::{Duration, Instant};

fn outcome(status: Option<u16>) -> Stage {
    match status {
        Some(204) => Stage::Done,
        Some(410) => Stage::Failed("Код больше не действует. Начните заново."),
        Some(401) => Stage::Failed("Ключ входа отозван или истёк. Войдите в браузере и привяжите приложение заново."),
        Some(409) => Stage::Failed("Эта привязка не поддерживает вход. Войдите в браузере и привяжите приложение заново."),
        Some(429) => Stage::Failed("Слишком много попыток. Подождите минуту и повторите."),
        Some(_) => Stage::Failed("Сайт не смог подтвердить запрос. Повторите попытку позже."),
        None => Stage::Failed("Сайт не отвечает. Проверьте подключение и повторите попытку."),
    }
}

const START_IN_APP: &str = "Начните привязку в приложении: настройки → профиль на сайте → «Связать приложение и сайт».";
const NOT_LINKED: &str = "Сначала войдите на сайт в браузере. Затем привяжите приложение в настройках профиля на сайте.";

impl App {
    pub(crate) fn web_login_ui(&mut self, ctx: &Context) {
        let Some(request) = &self.web_login else {
            return;
        };
        let (origin, stage, link) = (request.origin, request.stage, request.link);
        let left = request.expires.saturating_duration_since(Instant::now());
        if matches!(stage, Stage::Confirm | Stage::CheckingProfile) {
            if request
                .result
                .as_ref()
                .is_some_and(|result| result.is_closed())
            {
                self.web_login = None;
                return;
            }
            let failure = if origin != site_origin() {
                Some(Stage::Failed("Запрос открыт не для сайта этого приложения. Начните заново."))
            } else if left.is_zero() {
                Some(outcome(Some(410)))
            } else if link && !self.pairing_armed() {
                Some(Stage::Failed(START_IN_APP))
            } else if !link && self.site_login_token().is_none() {
                Some(Stage::Failed(NOT_LINKED))
            } else {
                None
            };
            if let Some(failure) = failure {
                let request = self.web_login.as_mut().unwrap();
                if let Some(result) = request.result.take() {
                    let _ = result.send(401);
                }
                request.stage = failure;
                ctx.request_repaint();
                return;
            }
            if stage == Stage::Confirm && link && request.profile.is_none() {
                self.check_pairing_profile();
                ctx.request_repaint();
                return;
            }
        }
        ctx.request_repaint_after(Duration::from_secs(1));
        let choice = match stage {
            Stage::Confirm => {
                let profile = request.profile.as_ref().map(|person| (person.name.as_str(), person.handle.as_str()));
                site_dialog::login(self, ctx, origin, &request.ticket[..6], left.as_secs() + 1, profile)
            }
            Stage::CheckingProfile => site_dialog::waiting(self, ctx, origin, "Проверяем профиль для привязки…"),
            Stage::Sending => site_dialog::waiting(self, ctx, origin, if link { "Привязываем приложение…" } else { "Подтверждаем вход…" }),
            Stage::Done => site_dialog::message(
                self,
                ctx,
                origin,
                if link { "Приложение привязано" } else { "Вход выполнен" },
                if link { "Управлять привязкой можно в настройках сайта или приложения." } else { "Вернитесь в браузер." },
                None,
            ),
            Stage::Failed(text) => {
                site_dialog::message(self, ctx, origin, if link { "Не удалось привязать приложение" } else { "Не удалось войти на сайт" }, text, None)
            }
        };
        match choice {
            Choice::Wait => {}
            // Dismissing never cancels an approval that is already on its way.
            Choice::Dismiss => {
                if link {
                    self.cancel_site_pairing();
                }
                self.web_login = None;
            }
            Choice::Accept => self.approve_web_login(),
        }
    }

    fn check_pairing_profile(&mut self) {
        let Some(account) = self.social_account() else { return };
        let Some(request) = self.web_login.as_mut() else { return };
        request.stage = Stage::CheckingProfile;
        let (origin, ticket) = (request.origin, request.ticket.clone());
        let sent = ticket.clone();
        self.task(
            async move { preview(origin, sent).await.map_err(|_| String::new()) },
            move |app, result| {
                let eligible = app.social_account().as_deref() == Some(account.as_str()) && app.pairing_armed();
                let Some(request) = app.web_login.as_mut().filter(|r| {
                    r.origin == origin && r.ticket == ticket && r.stage == Stage::CheckingProfile
                }) else { return };
                if !eligible {
                    request.stage = Stage::Failed(START_IN_APP);
                    return;
                }
                match result {
                    Ok((200, Some(profile))) => {
                        request.profile = Some(profile);
                        request.stage = Stage::Confirm;
                    }
                    Ok((204, _)) => request.stage = outcome(Some(500)),
                    Ok((status, _)) => request.stage = outcome(Some(status)),
                    Err(_) => request.stage = outcome(None),
                }
            },
        );
    }

    fn approve_web_login(&mut self) {
        if self.web_login.as_ref().is_some_and(|request| request.link) {
            self.approve_site_link();
            return;
        }
        let Some(request) = &self.web_login else {
            return;
        };
        let (origin, ticket) = (request.origin, request.ticket.clone());
        if origin != site_origin() || request.stage != Stage::Confirm {
            return;
        }
        let Some(account) = self.social_account() else { return };
        let login_token = self.site_login_token();
        let request = self.web_login.as_mut().unwrap();
        let Some(login_token) = login_token else {
            request.stage = Stage::Failed(NOT_LINKED);
            return;
        };
        request.stage = Stage::Sending;
        let result = request.result.take();
        let sent = ticket.clone();
        let used = login_token.clone();
        self.task(
            async move {
                let status = approve(origin, sent, login_token).await;
                if let Some(result) = result {
                    let _ = result.send(status.as_ref().copied().unwrap_or(502));
                }
                status.map_err(|_| String::new())
            },
            move |app, status| {
                let status = status.ok();
                if matches!(status, Some(401 | 409)) {
                    app.clear_site_login_token(&account, &used);
                }
                // The dialog may show another request by now.
                if let Some(request) = app.web_login.as_mut().filter(|r| r.origin == origin && r.ticket == ticket) {
                    request.stage = outcome(status);
                }
            },
        );
    }

    fn approve_site_link(&mut self) {
        let Some(request) = self.web_login.as_ref().filter(|r| {
            r.link && r.origin == site_origin() && r.stage == Stage::Confirm
        }) else { return };
        let Some(handle) = request.profile.as_ref().map(|profile| profile.handle.clone()) else { return };
        let Some((account, previous)) = self.begin_site_link() else { return };
        let request = self.web_login.as_mut().unwrap();
        request.stage = Stage::Sending;
        let (origin, ticket) = (request.origin, request.ticket.clone());
        let sent = ticket.clone();
        self.task(
            async move { connect(origin, sent, previous).await.map_err(|_| String::new()) },
            move |app, result| {
                let (status, reply) = result.map_or((None, None), |(status, reply)| (Some(status), reply));
                let linked = app.end_site_link(account, &handle, reply);
                if let Some(request) = app.web_login.as_mut().filter(|r| r.origin == origin && r.ticket == ticket) {
                    request.stage = if status == Some(204) {
                        linked.map_or_else(Stage::Failed, |_| Stage::Done)
                    } else {
                        outcome(status)
                    };
                }
            },
        );
    }
}

#[test]
fn every_answer_tells_what_to_do_next() {
    assert_eq!(outcome(Some(204)), Stage::Done);
    let texts = [Some(410), Some(401), Some(409), Some(429), Some(500), None].map(|s| match outcome(s) {
        Stage::Failed(text) => text,
        other => panic!("{other:?}"),
    });
    for (i, text) in texts.iter().enumerate() {
        assert!(!texts[..i].contains(text));
    }
}

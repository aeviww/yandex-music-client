use super::{approval::{approve, connect}, site_origin, Stage};
use crate::ui::site_dialog::{self, Choice};
use crate::App;
use eframe::egui::Context;
use std::time::{Duration, Instant};

fn outcome(status: Option<u16>) -> Stage {
    match status {
        Some(204) => Stage::Done,
        Some(410) => Stage::Failed("Код больше не действует. Начни вход на сайте заново."),
        Some(401) => {
            Stage::Failed("Яндекс не подтвердил аккаунт. Войди в mashiro заново и повтори.")
        }
        Some(409) => Stage::Failed("Открой нужный профиль на сайте и заново свяжи его с приложением."),
        Some(429) => Stage::Failed("Слишком много попыток. Подожди минуту и повтори."),
        Some(_) => Stage::Failed("Сайт не смог подтвердить вход. Повтори попытку позже."),
        None => Stage::Failed("Сайт не отвечает. Проверь подключение к интернету и повтори."),
    }
}

impl App {
    pub(crate) fn web_login_ui(&mut self, ctx: &Context) {
        let Some(request) = &self.web_login else {
            return;
        };
        let (origin, stage, link) = (request.origin, request.stage, request.link);
        let left = request.expires.saturating_duration_since(Instant::now());
        if stage == Stage::Confirm {
            if link && origin != site_origin() {
                self.web_login.as_mut().unwrap().stage = Stage::Failed("Открой привязку через кнопку в приложении, чтобы перейти на его сайт.");
                return;
            }
            if request
                .result
                .as_ref()
                .is_some_and(|result| result.is_closed())
            {
                self.web_login = None;
                return;
            }
            if left.is_zero() {
                self.web_login.as_mut().unwrap().stage = outcome(Some(410));
                return;
            }
            // The welcome screen explains that the site is waiting.
            if self.login {
                ctx.request_repaint_after(Duration::from_secs(1));
                return;
            }
        }
        ctx.request_repaint_after(Duration::from_secs(1));
        let choice = match stage {
            Stage::Confirm if self.uid <= 0 => site_dialog::message(
                self,
                ctx,
                origin,
                "Сначала войди в Яндекс",
                "Сайт узнаёт тебя по аккаунту Яндекса, а сейчас открыта только локальная музыка.",
                Some("Войти"),
            ),
            Stage::Confirm => {
                site_dialog::login(self, ctx, origin, &request.ticket[..6], left.as_secs() + 1, link)
            }
            Stage::Sending => site_dialog::waiting(self, ctx, origin, if link { "Привязываем приложение…" } else { "Подтверждаем вход…" }),
            Stage::Done => site_dialog::message(
                self,
                ctx,
                origin,
                if link { "Приложение привязано" } else { "Вход выполнен" },
                if link { "Управлять привязкой можно в настройках сайта или приложения." } else { "Вернись в браузер, страница уже обновилась." },
                None,
            ),
            Stage::Failed(text) => {
                site_dialog::message(self, ctx, origin, if link { "Не удалось привязать приложение" } else { "Не удалось войти на сайт" }, text, None)
            }
        };
        match choice {
            Choice::Wait => {}
            // Dismissing never cancels an approval that is already on its way.
            Choice::Dismiss => self.web_login = None,
            Choice::Accept if self.uid <= 0 => self.logout(),
            Choice::Accept => self.approve_web_login(),
        }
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
        let app_token = if origin == site_origin() { self.site_token() } else { None };
        let missing_link = origin == site_origin() && self.site_person().is_some() && app_token.is_none();
        let request = self.web_login.as_mut().unwrap();
        if missing_link {
            request.stage = outcome(Some(409));
            return;
        }
        request.stage = Stage::Sending;
        let result = request.result.take();
        let api = self.api.clone();
        let sent = ticket.clone();
        self.task(
            async move {
                let status = approve(api.auth(), origin, sent, app_token).await;
                if let Some(result) = result {
                    let answer = match status {
                        Ok(204) => 204,
                        Ok(_) => 403,
                        Err(_) => 502,
                    };
                    let _ = result.send(answer);
                }
                status.map_err(|_| String::new())
            },
            move |app, status| {
                // The dialog may show another request by now.
                if let Some(request) = app.web_login.as_mut().filter(|r| r.ticket == ticket) {
                    request.stage = outcome(status.ok());
                }
            },
        );
    }

    fn approve_site_link(&mut self) {
        let Some((account, previous)) = self.begin_site_link() else { return };
        let request = self.web_login.as_mut().unwrap();
        request.stage = Stage::Sending;
        let (origin, ticket) = (request.origin, request.ticket.clone());
        let sent = ticket.clone();
        let api = self.api.clone();
        self.task(
            async move { connect(api.auth(), origin, sent, previous).await.map_err(|_| String::new()) },
            move |app, result| {
                let (status, reply) = result.map_or((None, None), |(status, reply)| (Some(status), reply));
                app.end_site_link(account, reply);
                if let Some(request) = app.web_login.as_mut().filter(|r| r.ticket == ticket) {
                    request.stage = if status == Some(410) {
                        Stage::Failed("Код больше не действует. Начни привязку на сайте заново.")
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

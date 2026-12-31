use super::{approval::approve, Stage};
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
        let (origin, stage) = (request.origin, request.stage);
        let left = request.expires.saturating_duration_since(Instant::now());
        if stage == Stage::Confirm {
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
                site_dialog::login(self, ctx, origin, &request.ticket[..6], left.as_secs() + 1)
            }
            Stage::Sending => site_dialog::waiting(self, ctx, origin, "Подтверждаем вход…"),
            Stage::Done => site_dialog::message(
                self,
                ctx,
                origin,
                "Вход выполнен",
                "Вернись в браузер, страница уже обновилась.",
                None,
            ),
            Stage::Failed(text) => {
                site_dialog::message(self, ctx, origin, "Не удалось войти на сайт", text, None)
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
        let Some(request) = &mut self.web_login else {
            return;
        };
        request.stage = Stage::Sending;
        let (origin, ticket) = (request.origin, request.ticket.clone());
        let result = request.result.take();
        let api = self.api.clone();
        let sent = ticket.clone();
        self.task(
            async move {
                let status = approve(api.auth(), origin, sent).await;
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
}

#[test]
fn every_answer_tells_what_to_do_next() {
    assert_eq!(outcome(Some(204)), Stage::Done);
    let texts = [Some(410), Some(401), Some(429), Some(500), None].map(|s| match outcome(s) {
        Stage::Failed(text) => text,
        other => panic!("{other:?}"),
    });
    for (i, text) in texts.iter().enumerate() {
        assert!(!texts[..i].contains(text));
    }
}

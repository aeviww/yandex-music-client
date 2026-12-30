use super::approval::approve;
use crate::ui::site_dialog::{self, Choice};
use crate::App;
use eframe::egui::Context;
use std::time::Duration;

impl App {
    pub(crate) fn web_login_ui(&mut self, ctx: &Context) {
        let Some(request) = &self.web_login else {
            return;
        };
        if self.login || self.uid <= 0 || request.result.is_closed() {
            self.web_login = None;
            return;
        }
        ctx.request_repaint_after(Duration::from_secs(1));
        let choice = site_dialog::login(self, ctx, &request.ticket[..6]);
        if choice == Choice::Dismiss {
            self.web_login = None;
        } else if choice == Choice::Accept {
            let request = self.web_login.take().unwrap();
            let api = self.api.clone();
            tokio::spawn(async move {
                let status = approve(api.auth(), request.ticket).await.unwrap_or(502);
                let _ = request.result.send(status);
            });
        }
    }
}

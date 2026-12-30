use super::*;
use crate::updates::{installed, Branch, State};

fn text(ui: &mut Ui, message: &str) {
    ui.add(
        Label::new(
            RichText::new(message)
                .font(font(14., false))
                .color(ink_dim()),
        )
        .wrap(),
    );
}
impl App {
    fn branch_picker(&mut self, ui: &mut Ui) {
        let accent = self.accent();
        let active = self.prefs.updates.branch;
        ui.horizontal(|ui| {
            label(ui, "Ветка обновлений", 14., true, ink());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                for branch in [Branch::V2, Branch::Native] {
                    let chosen = branch == active;
                    if btn(
                        ui,
                        branch.name(),
                        76.,
                        32.,
                        if chosen {
                            blend(surface(), accent, 0.16)
                        } else {
                            surface_hover()
                        },
                        if chosen { accent } else { ink_dim() },
                        14.,
                    )
                    .clicked()
                        && !chosen
                    {
                        self.prefs.updates.branch = branch;
                        self.prefs.updates.dismissed.clear();
                        self.updates = State::default();
                        self.save_prefs();
                    }
                }
            });
        });
        if active == Branch::V2 {
            ui.add_space(6.);
            text(
                ui,
                "Ветка v2 содержит сборки Tauri. Их можно установить вручную со страницы релиза.",
            );
        }
    }

    pub(super) fn update_settings(&mut self, ui: &mut Ui) {
        let a = self.accent();
        let (branch, version) = installed();
        text(
            ui,
            &format!("Установлена версия {version} · {}", branch.name()),
        );
        ui.add_space(16.);
        settings::settings_card(ui, |ui| {
            ui.add_enabled_ui(!self.updates.busy && !self.updates.ready, |ui| {
                self.branch_picker(ui);
                ui.add_space(10.);
                line(ui);
                let mut enabled = self.prefs.updates.automatic == Some(true);
                settings::row(
                    ui,
                    "Автообновления",
                    "Устанавливать совместимые сборки в фоне.",
                    |ui| settings::switch(ui, &mut enabled, a),
                );
                if self.prefs.updates.automatic != Some(enabled) {
                    self.prefs.updates.automatic = Some(enabled);
                    self.save_prefs();
                    if enabled {
                        self.updates.checked = None;
                    }
                }
            });
            let previous = self.prefs.updates.notify;
            settings::row(ui, "Уведомления об обновлениях", "", |ui| {
                settings::switch(ui, &mut self.prefs.updates.notify, a);
            });
            if previous != self.prefs.updates.notify {
                self.updates.checked = None;
                self.save_prefs();
            }
        });
        ui.add_space(16.);
        if !self.updates.message.is_empty() {
            text(ui, &self.updates.message);
            ui.add_space(10.);
        }
        if !self.updates.busy
            && !self.updates.ready
            && btn(
                ui,
                "Проверить обновления",
                210.,
                38.,
                a,
                accent_text(a),
                14.,
            )
            .clicked()
        {
            self.check_updates(true);
        }
    }

    pub(super) fn update_dialog(&mut self, ctx: &Context) {
        let first = self.prefs.updates.automatic.is_none();
        if !first {
            self.check_updates(false);
            if !self.updates.show {
                return;
            }
        }
        let a = self.accent();
        let frame = egui::Frame::new()
            .fill(surface())
            .stroke((1., divider()))
            .corner_radius(18.)
            .inner_margin(26);
        Modal::new(Id::new(("updates", first)))
            .frame(frame)
            .show(ctx, |ui| {
                self.update_content(ui, ctx, first, a);
            });
    }

    fn update_content(&mut self, ui: &mut Ui, ctx: &Context, first: bool, a: Color32) {
        let width = (ctx.screen_rect().width() - 72.).clamp(260., 440.);
        ui.set_width(width);
        ui.horizontal(|ui| {
            label(ui, DOWNLOAD_SIMPLE, 18., false, a);
            label(
                ui,
                format!("mashiro   /   {}", self.prefs.updates.branch.name()),
                12.,
                true,
                a,
            );
        });
        ui.add_space(12.);
        if first {
            label(ui, "Обновлять mashiro автоматически?", 21., true, ink());
            ui.add_space(10.);
            text(ui,"mashiro будет скачивать и устанавливать новые версии в фоне. Обновление вступит в силу после перезапуска.");
            ui.add_space(18.);
            self.branch_picker(ui);
            ui.add_space(16.);
            text(ui,"Если выбрать только уведомления, ты всё равно увидишь версию и описание каждого нового релиза.");
            ui.add_space(22.);
            ui.horizontal_wrapped(|ui| {
                for (value, name, w) in [
                    (true, "Включить", 155.),
                    (false, "Только уведомления", 195.),
                ] {
                    if btn(
                        ui,
                        name,
                        w,
                        40.,
                        if value { a } else { surface_hover() },
                        if value { accent_text(a) } else { ink() },
                        14.,
                    )
                    .clicked()
                    {
                        self.prefs.updates.automatic = Some(value);
                        self.prefs.updates.notify = true;
                        self.save_prefs();
                        ctx.request_repaint();
                    }
                }
            });
        } else if let Some(release) = self.updates.release.clone() {
            self.release_content(ui, ctx, width, a, release);
        }
    }

    fn release_content(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        width: f32,
        a: Color32,
        release: crate::updates::Update,
    ) {
        label(
            ui,
            format!("Новая версия {}", release.version),
            23.,
            true,
            ink(),
        );
        ui.add_space(12.);
        ScrollArea::vertical()
            .id_salt(&release.tag)
            .max_height((ctx.screen_rect().height() - 300.).clamp(80., 275.))
            .show(ui, |ui| {
                ui.set_min_width(width - 16.);
                for line in release.notes.lines() {
                    let line = line.trim();
                    if line.is_empty() {
                        ui.add_space(6.);
                    } else if line.starts_with('#') {
                        ui.add_space(5.);
                        ui.label(
                            RichText::new(line.trim_start_matches('#').trim())
                                .font(font(15., true))
                                .color(ink()),
                        );
                    } else {
                        text(ui, line);
                    }
                }
            });
        ui.add_space(14.);
        line(ui);
        ui.add_space(12.);
        if !release.compatible() {
            text(
                ui,
                "Для этой сборки доступна ручная установка со страницы релиза.",
            );
        } else {
            text(ui, &self.updates.message);
        }
        ui.add_space(16.);
        ui.horizontal_wrapped(|ui| {
            if release.compatible()
                && !self.updates.busy
                && !self.updates.ready
                && btn(ui, "Установить", 130., 38., a, accent_text(a), 14.).clicked()
            {
                self.install_update();
            }
            if btn(ui, "На GitHub", 112., 38., surface_hover(), ink(), 14.).clicked() {
                let _ = webbrowser::open(&release.url());
            }
            if btn(
                ui,
                if self.updates.ready {
                    "Понятно"
                } else {
                    "Закрыть"
                },
                105.,
                38.,
                surface_hover(),
                ink(),
                14.,
            )
            .clicked()
            {
                self.prefs.updates.dismissed = release.tag;
                self.updates.show = false;
                self.save_prefs();
            }
        });
    }
}

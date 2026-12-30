use super::settings::{row, settings_card, switch};
use super::*;

impl App {
    pub(super) fn discord_settings(&mut self, ui: &mut Ui) {
        let accent = self.accent();
        let status = self.discord.status();
        let has_track = self.current().is_some();
        let prefs = &mut self.prefs.discord;
        let mut changed = false;

        settings_card(ui, |ui| {
            row(
                ui,
                "Показывать статус",
                "Discord должен быть запущен на этом компьютере.",
                |ui| switch(ui, &mut prefs.enabled, accent),
            );
            row(
                ui,
                "Application ID",
                "Оставь пустым, чтобы вернуть приложение по умолчанию.",
                |ui| {
                    let width = ui.available_width().clamp(115., 248.);
                    changed = input(
                        ui,
                        &mut prefs.application_id,
                        "Стандартный ID mashiro",
                        vec2(width, 34.),
                        false,
                    )
                    .changed();
                },
            );
            for (name, description, value, hint) in [
                (
                    "Первая строка",
                    "Шаблон поддерживает {title}, {artist} и {album}.",
                    &mut prefs.details,
                    "{title}",
                ),
                (
                    "Вторая строка",
                    "Шаблон поддерживает {title}, {artist} и {album}.",
                    &mut prefs.state,
                    "{artist}",
                ),
                (
                    "Текст кнопки",
                    "Подпись ссылки на Яндекс Музыку.",
                    &mut prefs.button,
                    "Слушать в Яндекс Музыке",
                ),
            ] {
                row(ui, name, description, |ui| {
                    let width = ui.available_width().clamp(115., 248.);
                    input(ui, value, hint, vec2(width, 34.), false);
                });
            }
            row(
                ui,
                "mashiro Native",
                "Показывать в статусе кнопку со ссылкой на GitHub проекта.",
                |ui| switch(ui, &mut prefs.native_button, accent),
            );
            row(
                ui,
                "Обложка трека",
                "Обложка альбома как большая картинка статуса.",
                |ui| switch(ui, &mut prefs.artwork, accent),
            );
            row(
                ui,
                "Таймер трека",
                "Показывать, сколько осталось до конца трека.",
                |ui| switch(ui, &mut prefs.time, accent),
            );
        });
        ui.add_space(12.);
        let (title, detail, dot) = if !prefs.enabled {
            ("Выключено", "Статус скрыт в Discord.".to_owned(), ink_dim())
        } else if status.connected {
            (
                "Подключено",
                status.user.map_or_else(
                    || "Статус обновляется вместе с треком.".into(),
                    |user| format!("{user} · Статус обновляется вместе с треком."),
                ),
                Color32::from_rgb(132, 218, 164),
            )
        } else if let Some(error) = status.error {
            ("Ошибка подключения", error, Color32::LIGHT_RED)
        } else {
            (
                "Ожидает воспроизведения",
                "Включи трек, чтобы увидеть статус.".to_owned(),
                accent,
            )
        };
        settings_card(ui, |ui| {
            ui.horizontal(|ui| {
                let (dot_rect, _) = ui.allocate_exact_size(vec2(9., 9.), Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 4., dot);
                label(ui, title, 13., true, ink());
            });
            ui.add(Label::new(RichText::new(detail).color(ink_dim()).size(12.)).wrap());
        });
        ui.add_space(8.);
        if changed {
            self.discord.validation = None;
        }
        let enabled = prefs.enabled;
        let id = prefs.client_id().to_owned();
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    enabled,
                    Button::new("Переподключиться").min_size(vec2(0., 34.)),
                )
                .clicked()
            {
                self.discord.reconnect += 1;
            }
            if ui
                .add_enabled(
                    enabled && has_track,
                    Button::new("Отправить статус").min_size(vec2(0., 34.)),
                )
                .on_disabled_hover_text("Включи трек, чтобы отправить статус")
                .clicked()
            {
                self.discord.republish += 1;
            }
            if ui
                .add_enabled(
                    !self.discord.validating,
                    Button::new(if self.discord.validating {
                        "Проверяем ID…"
                    } else {
                        "Проверить ID"
                    })
                    .min_size(vec2(0., 34.)),
                )
                .clicked()
            {
                self.discord.validating = true;
                self.discord.validation = None;
                let checked = id.clone();
                self.task(
                    crate::discord::validate_discord_app(id),
                    move |app, result| {
                        app.discord.validating = false;
                        if app.prefs.discord.client_id() == checked {
                            app.discord.validation = Some(result);
                        }
                    },
                );
            }
        });
        if let Some(result) = &self.discord.validation {
            let (message, color) = match result {
                Ok(name) => (format!("Приложение Discord · {name}"), ink_dim()),
                Err(error) => (error.clone(), Color32::LIGHT_RED),
            };
            ui.add(Label::new(RichText::new(message).size(12.).color(color)).wrap());
        }
    }
}

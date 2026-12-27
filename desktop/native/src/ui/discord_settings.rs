use super::settings::{row, switch};
use super::*;

const BLURPLE: Color32 = Color32::from_rgb(161, 168, 255);
const BLURPLE_SURFACE: Color32 = Color32::from_rgb(29, 30, 55);

impl App {
    pub(super) fn discord_settings(&mut self, ui: &mut Ui) {
        let accent = self.accent();
        let status = self.discord.status();
        let prefs = &mut self.prefs.discord;
        let (connection, color) = if !prefs.enabled {
            ("Выключено".to_owned(), DIM)
        } else if status.connected {
            (
                status.user.map_or_else(
                    || "Подключено".into(),
                    |user| format!("Подключено · {user}"),
                ),
                Color32::from_rgb(132, 218, 164),
            )
        } else if status.error.is_some() {
            ("Подключение не удалось".into(), Color32::LIGHT_RED)
        } else {
            ("Ожидает воспроизведения".into(), BLURPLE)
        };
        egui::Frame::new()
            .fill(SURFACE)
            .stroke(Stroke::new(1_f32, LINE))
            .corner_radius(ART_RADIUS)
            .inner_margin(16)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (tile, _) = ui.allocate_exact_size(vec2(48., 48.), Sense::hover());
                    ui.painter().rect_filled(tile, 10., BLURPLE_SURFACE);
                    ui.painter().text(
                        tile.center(),
                        Align2::CENTER_CENTER,
                        DISCORD,
                        font(27., false),
                        BLURPLE,
                    );
                    ui.add_space(8.);
                    ui.vertical(|ui| {
                        label(ui, "Показывать текущий трек", 15., true, WHITE);
                        label(ui, connection, 12., false, color);
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        switch(ui, &mut prefs.enabled, accent);
                    });
                });
                if let Some(error) = status.error.filter(|_| prefs.enabled) {
                    ui.add_space(8.);
                    ui.add(
                        Label::new(RichText::new(error).size(12.).color(Color32::LIGHT_RED)).wrap(),
                    );
                }
            });
        ui.add_space(16.);
        heading(ui, "Карточка трека");
        for (name, description, value, hint) in [
            (
                "Первая строка",
                "Название трека по умолчанию.",
                &mut prefs.details,
                "{title}",
            ),
            (
                "Вторая строка",
                "Имя исполнителя по умолчанию.",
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
        label(
            ui,
            "Переменные в шаблоне  {title}  ·  {artist}  ·  {album}",
            12.,
            false,
            DIM,
        );
        ui.add_space(7.);
        egui::Frame::new()
            .fill(SURFACE)
            .corner_radius(ART_RADIUS)
            .inner_margin(Margin::symmetric(16, 8))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                for (index, (name, value)) in [
                    ("Обложка", &mut prefs.artwork),
                    ("Время воспроизведения", &mut prefs.time),
                ]
                .into_iter()
                .enumerate()
                {
                    if index != 0 {
                        line(ui);
                    }
                    ui.horizontal(|ui| {
                        label(ui, name, 13., true, WHITE);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            switch(ui, value, accent);
                        });
                    });
                }
            });

        ui.add_space(16.);
        heading(ui, "Подключение");
        let mut changed = false;
        row(
            ui,
            "Application ID",
            "Оставь поле пустым, чтобы использовать ID Mashiro.",
            |ui| {
                let width = ui.available_width().clamp(115., 248.);
                changed = input(
                    ui,
                    &mut prefs.application_id,
                    "Стандартный ID Mashiro",
                    vec2(width, 34.),
                    false,
                )
                .changed();
            },
        );
        if changed {
            self.discord.validation = None;
        }
        let enabled = prefs.enabled;
        let id = prefs.client_id().to_owned();
        ui.horizontal_wrapped(|ui| {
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
            if ui
                .add_enabled(
                    enabled,
                    Button::new("Переподключиться").min_size(vec2(0., 34.)),
                )
                .clicked()
            {
                self.discord.reconnect += 1;
            }
        });
        if let Some(result) = &self.discord.validation {
            let (message, color) = match result {
                Ok(name) => (format!("Приложение Discord · {name}"), DIM),
                Err(error) => (error.clone(), Color32::LIGHT_RED),
            };
            ui.add(Label::new(RichText::new(message).size(12.).color(color)).wrap());
        }
    }
}

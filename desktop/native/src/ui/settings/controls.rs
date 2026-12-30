use super::*;

impl App {
    pub(super) fn controls_for(&mut self, ui: &mut Ui, i: usize, a: Color32, ctx: &Context) {
        if i != 13 {
            self.together.seed_reveal = None;
            self.together.confirm_forget = false;
        }
        match i {
            17 => return self.share_settings(ui, a),
            16 => return self.ducking_settings(ui, a),
            15 => return self.update_settings(ui),
            12 => return self.discord_settings(ui),
            13 => return self.together_settings(ui),
            _ => {}
        }
        let p = &mut self.prefs;
        match i {
            0 => {
                if btn(ui, &format!("{PENCIL}   Конструктор темы"), 202., 40., a, accent_text(a), 14.).clicked(){
                    self.studio.editing=true;
                }
                ui.add_space(20.);
                let mut appearance_changed = super::appearance::appearance_cards(ui, p, a);
                let (changed, reload) = self.theme_catalog.show(ui, p, a);
                appearance_changed |= changed;
                ui.add_space(20.);
                row(
                    ui,
                    "Цвет акцента",
                    "Кнопки, шкала воспроизведения и выбранные элементы.",
                    |ui| {
                        ui.color_edit_button_srgb(&mut p.accent);
                    },
                );
                ui.horizontal_wrapped(|ui| {
                    for rgb in [
                        [255, 181, 158],
                        [255, 39, 144],
                        [175, 157, 255],
                        [144, 227, 193],
                        [255, 255, 255],
                        [111, 176, 255],
                        [255, 207, 93],
                    ] {
                        if btn(
                            ui,
                            if p.accent == rgb { CHECK } else { "" },
                            32.,
                            32.,
                            Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
                            Color32::BLACK,
                            17.,
                        )
                        .clicked()
                        {
                            p.accent = rgb
                        }
                    }
                });
                ui.add_space(20.);
                row(
                    ui,
                    "Анимации",
                    "Плавные переходы, движение волны и выделение при наведении.",
                    |ui| switch(ui, &mut p.motion, a),
                );

                if reload {
                    self.load_theme_catalog();
                }
                if appearance_changed {
                    self.save_prefs();
                    ctx.request_repaint();
                }
            }
            1 => {
                row(
                    ui,
                    "Боковая панель",
                    "Ширина панели навигации в пикселях.",
                    |ui| slider(ui, &mut p.width, 192., 284.),
                );
                row(
                    ui,
                    "Отступы страницы",
                    "Расстояние от края до содержимого.",
                    |ui| slider(ui, &mut p.padding, 12., 56.),
                );
                row(
                    ui,
                    "Поиск",
                    "Показывать строку поиска в верхней панели.",
                    |ui| switch(ui, &mut p.show_search, a),
                );
            }
            2 => {
                row(ui, "Копирование трека", "", |ui| {
                    ComboBox::from_id_salt("track-format")
                        .selected_text(format!("Артист{}Трек", p.copy_separator.replace('\n', " ↵ ")))
                        .show_ui(ui, |ui| {
                            for (name, separator) in [("Артист - Трек", " - "), ("Артист — Трек", " — "), ("Артист ↵ Трек", "\n")] {
                                ui.selectable_value(&mut p.copy_separator, separator.into(), name);
                            }
                        });
                });
                row(ui, "Отмена действий", "Отложить отправку изменений на 3 секунды.", |ui| {
                    switch(ui, &mut p.undo_actions, a)
                });
                heading(ui, "Визуальные эффекты");
                row(ui, "Анимации интерфейса", "Плавные переходы между страницами, появление меню и движение элементов.", |ui| switch(ui, &mut p.motion, a));
                heading(ui, "Окно и запуск");
                row(
                    ui,
                    "Закрывать в трей",
                    "Плеер и комната продолжат работать после закрытия окна.",
                    |ui| {
                        ui.add_enabled_ui(self.tray.available(), |ui| {
                            switch(ui, &mut p.close_to_tray, a)
                        });
                    },
                );
                row(ui, "Восстанавливать очередь после запуска", "Возвращать последний трек, очередь и позицию воспроизведения.", |ui| switch(ui, &mut p.resume_session, a));
                if p.resume_session {
                    row(ui, "Сразу продолжать воспроизведение", "Восстановленный трек заиграет с сохранённой позиции.", |ui| switch(ui, &mut p.resume_autoplay, a));
                }
                heading(ui, "Воспроизведение");
                row(ui, "Автоскип дизлайкнутых треков", "Пропускать треки, отмеченные как «Не нравится».", |ui| switch(ui, &mut p.auto_skip_disliked, a));
                row(ui, "Подрезать тишину в конце трека", "Переходить дальше, обнаружив длительную тишину в конце дорожки.", |ui| switch(ui, &mut p.trim_silence, a));
                settings_card(ui, |ui| {
                    label(ui, "Когда очередь закончилась", 13., true, ink());
                    label(ui, "Остановить, повторить очередь или продолжить Моей волной.", 12., false, ink_dim());
                    ui.add_space(6.);
                    ui.horizontal_wrapped(|ui| {
                        for (mode, caption) in [(preferences::QueueEnd::Stop, "Остановиться"), (preferences::QueueEnd::Repeat, "Повтор плейлиста"), (preferences::QueueEnd::Wave, "Моя волна по плейлисту")] {
                            if pill(ui, caption, p.queue_end == mode) { p.queue_end = mode; }
                        }
                    });
                });
                row(
                    ui,
                    "Автопереход",
                    "Включать следующий трек после завершения текущего.",
                    |ui| switch(ui, &mut p.autoplay, a),
                );
                let sync_pins = p.sync_pins;
                heading(ui, "Синхронизация с Яндекс Музыкой");
                ui.add_enabled_ui(self.uid != 0, |ui| {
                    row(
                        ui,
                        "Закреплённые треки",
                        "Хранит закрепления в приватном плейлисте. При отключении вернётся локальный список.",
                        |ui| switch(ui, &mut p.sync_pins, a),
                    );
                });
                heading(ui, "Фильтры контента");
                settings_card(ui, |ui| {
                    label(ui, "Что делать с AI-треками", 13., true, ink());
                    label(ui, "Реакция на треки, помеченные базой Slopless.", 12., false, ink_dim());
                    ui.add_space(6.);
                    ui.horizontal_wrapped(|ui| {
                        for (mode, caption) in [(preferences::AiAction::None, "Ничего не делать"), (preferences::AiAction::Skip, "Пропускать"), (preferences::AiAction::Dislike, "Ставить дизлайк и пропускать")] {
                            if pill(ui, caption, p.ai_action == mode) { p.ai_action = mode; }
                        }
                    });
                });
                let before = p.censor;
                let mut retry_censor = false;
                row(
                    ui,
                    "Обход цензуры · FckCensor",
                    "При наличии альтернативы в FckCensorData будет использована она.",
                    |ui| switch(ui, &mut p.censor, a),
                );
                if p.censor {
                    row(
                        ui,
                        "Пометка о подмене",
                        "Показывать «без цензуры» в плеере.",
                        |ui| switch(ui, &mut p.censor_badge, a),
                    );
                    if let Some(n) = media::censor_count() {
                        label(ui, format!("Каталог: {n} треков"), 12., false, ink_dim());
                    } else if let Some(error) = media::censor_error() {
                        ui.add(
                            Label::new(
                                RichText::new(format!("Каталог FckCensor · {error}"))
                                    .color(Color32::LIGHT_RED)
                                    .size(12.),
                            )
                            .wrap(),
                        );
                        retry_censor = pill(ui, "Повторить загрузку", false);
                    } else {
                        label(ui, "Загрузка каталога FckCensor…", 12., false, ink_dim());
                    }
                    ui.horizontal(|ui| {
                        if pill(ui, "FckCensorData", false) {
                            let _ = webbrowser::open("https://github.com/Hazzz895/FckCensorData");
                        }
                        if pill(ui, "FckCensor", false) {
                            let _ = webbrowser::open("https://github.com/Hazzz895/FckCensor");
                        }
                    });
                }
                let changed = before != p.censor;
                let enabled = p.censor;
                let pins_changed = sync_pins != p.sync_pins;
                ui.add_space(8.);
                if pill(ui, "Заменить цензурированные треки", false) {
                    self.start_replacements(None);
                }
                if changed || pins_changed {
                    self.save_prefs();
                }
                if pins_changed {
                    self.load_track_pins();
                }
                if retry_censor {
                    self.retry_censor_catalog();
                }
                if changed {
                    if enabled {
                        self.refresh_censor_catalog();
                    }
                    self.reload_current_source();
                }
            }
            3 => {
                row(
                    ui,
                    "Высота плеера",
                    "Высота нижней панели в пикселях.",
                    |ui| slider(ui, &mut p.player_height, 74., 102.),
                );
                let volume = &p.local_style.design.layout.player.volume;
                let visible = p.volume_display(volume) != studio::VolumeDisplay::Slider;
                let mut enabled = visible;
                row(ui, "Громкость в процентах", "", |ui| switch(ui, &mut enabled, a));
                if visible != enabled {
                    p.set_volume_percent(enabled);
                }
                let mut selected = None;
                heading(ui, "Качество звука");
                ui.horizontal_wrapped(|ui| {
                    for (key, name) in [
                        ("low", "Низкое"),
                        ("normal", "Обычное"),
                        ("high", "Высокое"),
                        ("lossless", "Lossless"),
                    ] {
                        if pill(ui, name, p.quality == key) {
                            selected = Some(key)
                        }
                    }
                });
                if let Some(key) = selected {
                    self.change_quality(key);
                }
            }
            4 => {
                row(
                    ui,
                    "Ширина окна",
                    "Размер мини-плеера в пикселях.",
                    |ui| slider(ui, &mut p.mini_width, 350., 640.),
                );
                row(
                    ui,
                    "Поверх всех окон",
                    "Оставлять мини-плеер на переднем плане.",
                    |ui| switch(ui, &mut p.mini_top, a),
                );
                row(
                    ui,
                    "Визуализатор",
                    "Фоновая анимация под музыку.",
                    |ui| switch(ui, &mut p.mini_wave, a),
                );
                if pill(ui, "Открыть мини-плеер", true) {
                    self.switch_mini(ctx)
                }
            }
            5 => {
                row(
                    ui,
                    "Эквалайзер",
                    "Настройки применяются во время воспроизведения.",
                    |ui| switch(ui, &mut p.eq_on, a),
                );
                ui.horizontal_wrapped(|ui| {
                    for (name, bands) in [
                        ("Ровно", [0; 10]),
                        ("Басы", [6, 5, 4, 2, 0, 0, 0, 0, 0, 0]),
                        ("Голос", [-2, -1, 0, 2, 4, 4, 3, 1, 0, -1]),
                        ("Поп", [-1, 1, 3, 4, 3, 1, 0, -1, -1, -2]),
                        ("Рок", [5, 3, 1, -1, -1, 1, 3, 4, 4, 3]),
                        ("Электроника", [5, 4, 2, 0, -1, 1, 2, 3, 4, 4]),
                        ("Ночь", [-3, -2, -1, 0, 1, 2, 1, 0, -1, -2]),
                    ] {
                        if pill(ui, name, p.eq == bands) {
                            p.eq = bands;
                            p.eq_on = true
                        }
                    }
                });
                ui.add_space(20.);
                ui.columns(10, |cols| {
                    for (k, col) in cols.iter_mut().enumerate() {
                        col.vertical_centered(|ui| {
                            label(ui, format!("{:+}", p.eq[k]), 12., false, a);
                            ui.spacing_mut().slider_width = 165.;
                            if ui
                                .add(
                                    Slider::new(&mut p.eq[k], -12..=12)
                                        .vertical()
                                        .show_value(false),
                                )
                                .changed()
                            {
                                p.eq_on = true
                            }
                            label(ui, audio::HZ[k].to_string(), 11., false, ink_dim());
                        });
                    }
                });
                self.apply_eq();
            }
            6 => super::lyrics::options(ui, p, a, None),
            7 => {
                row(
                    ui,
                    "Плейлисты",
                    "Показывать список в боковой панели.",
                    |ui| switch(ui, &mut p.show_playlists, a),
                );
                row(
                    ui,
                    "Обложки",
                    "Показывать обложки рядом с названиями.",
                    |ui| switch(ui, &mut p.show_covers, a),
                );
            }
            8 => {
                let path = p.folder.clone();
                row(
                    ui,
                    "Папка с музыкой",
                    if path.is_empty() {
                        "Папка не выбрана"
                    } else {
                        &path
                    },
                    |ui| {
                        if pill(ui, "Выбрать папку", false) {
                            if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                self.scan(path.to_string_lossy().into_owned())
                            }
                        }
                    },
                );
            }
            9 => {
                row(
                    ui,
                    "Обложки в памяти",
                    "Максимальное количество изображений.",
                    |ui| {
                        ui.add(Slider::new(&mut p.cache_size, 48..=300));
                    },
                );
                row(
                    ui,
                    "Очистить кеш",
                    &format!("Обложек в памяти — {}", self.images.len()),
                    |ui| {
                        if pill(ui, "Очистить", false) {
                            crate::lyrics::lrclib::clear_cache();
                            self.player.prepared = None;
                            self.player.prefetch = None;
                            self.view.catalog_cache.clear();
                            crate::image_cache::clear();
                            self.images.clear();
                            self.palettes.clear();
                        }
                    },
                );
            }
            10 => {
                row(
                    ui,
                    "Горячие клавиши",
                    "Управление в окне приложения.",
                    |ui| switch(ui, &mut p.shortcuts, a),
                );
                row(ui, "Шаг перемотки", "За одно нажатие клавиши.", |ui| {
                    ui.add(Slider::new(&mut p.seek_seconds, 1..=60).suffix(" с"));
                });
                row(ui, "Шаг громкости", "За одно нажатие клавиши.", |ui| {
                    ui.add(Slider::new(&mut p.volume_percent, 1..=100).suffix(" %"));
                });
                #[cfg(windows)]
                {
                    row(
                        ui,
                        "Глобальные горячие клавиши",
                        "Работают даже когда окно свёрнуто. Сочетания можно настроить ниже.",
                        |ui| switch(ui, &mut p.global_keys, a),
                    );
                    self.global_key_editor(ui, a);
                    if !self.view.keys.failed.is_empty() {
                        label(
                            ui,
                            format!(
                                "Не удалось зарегистрировать {}",
                                self.view.keys.failed.join(", ")
                            ),
                            12.,
                            false,
                            Color32::LIGHT_RED,
                        );
                    }
                }
                heading(ui, "В приложении");
                for (action, key) in [
                    ("Воспроизведение / пауза", "Пробел / K"),
                    ("Следующий трек", "N / Ctrl + →"),
                    ("Предыдущий трек", "P / Ctrl + ←"),
                    ("Перемотка", "← / J    → / L"),
                    ("Громкость", "↑ / ↓"),
                    ("Лайк / дизлайк", "F / D"),
                    ("Повтор / перемешивание", "R / S"),
                    ("Без звука", "M"),
                    ("Очередь", "Q"),
                    ("Текст песни", "W"),
                    ("Полный экран", "F11"),
                    ("Закрыть", "Esc"),
                ] {
                    ui.horizontal(|ui| {
                        ui.set_height(44.);
                        label(ui, action, 13., true, ink());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            for k in key.rsplit(" + ") {
                                egui::Frame::new()
                                    .fill(surface_hover())
                                    .inner_margin(Margin::symmetric(10, 5))
                                    .corner_radius(6.)
                                    .show(ui, |ui| label(ui, k, 12., true, ink()));
                            }
                        });
                    });
                    line(ui);
                }
            }
            14 => {
                heading(ui, "Приватность");
                let previous_privacy = p.hide_account;
                row(ui, "Скрывать никнейм аккаунта", "Не показывать имя и логин Яндекс Музыки в интерфейсе.", |ui| switch(ui, &mut p.hide_account, a));
                ui.small("Чтобы скрыть отдельный плейлист, нажми на него правой кнопкой мыши и выбери «Скрыть». Скрытые плейлисты остаются внизу коллекции; данные в Яндекс Музыке не меняются.");
                let privacy_changed = previous_privacy != p.hide_account;
                heading(ui, "Аналитика");
                let mut analytics_changed = false;
                if analytics::available() {
                    let before = p.analytics.consent == Some(true);
                    let mut enabled = before;
                    row(ui, "делиться статистикой", "мне очень приятно видеть, сколько людей пользуются mashiro. эти циферки мотивируют меня пилить приложение дальше :)", |ui| switch(ui, &mut enabled, a));
                    if enabled != before {
                        analytics_changed = self.analytics.set_consent(&mut p.analytics, enabled);
                    }
                    ui.add(Label::new(RichText::new("я увижу, сколько раз запускали приложение, слушали музыку, включали \"мою волну\" и открывали тексты песен. каждое действие учитывается один раз за запуск.\n\nна analytics.aevi.lol отправляются эти события, версия приложения и случайный id установки. я не получаю названия треков и данные аккаунта. id сохраняется между запусками. если ты отключишь статистику, приложение удалит его с устройства.").size(12.).color(ink_dim())).wrap());
                }
                heading(ui, "Локальная статистика");
                let previous_stats = p.track_stats;
                row(
                    ui,
                    "История прослушиваний",
                    "Сохранять статистику на этом компьютере.",
                    |ui| switch(ui, &mut p.track_stats, a),
                );
                if privacy_changed || analytics_changed || previous_stats != p.track_stats {
                    self.save_prefs();
                }
            }
            _ => {
                ui.horizontal(|ui| {
                    ui.image((self.logo.id(), Vec2::splat(56.)));
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            label(ui, "mashiro", 18., true, ink());
                            label(ui, "PRE-RELEASE", 10., true, a);
                        });
                        label(
                            ui,
                            "Неофициальный десктоп-клиент Яндекс Музыки",
                            12.,
                            false,
                            ink_dim(),
                        );
                        label(
                            ui,
                            format!("{}  ·  noweb  ·  Rust / egui", env!("CARGO_PKG_VERSION")),
                            13.,
                            false,
                            ink_dim(),
                        );
                    });
                });
                ui.add_space(16.);
                ui.horizontal(|ui| {
                    for (title, url) in [
                        ("aeviww", "https://github.com/aeviww"),
                        (
                            "Исходный код",
                            "https://github.com/aeviww/yandex-music-client",
                        ),
                        ("AGPL-3.0", "https://www.gnu.org/licenses/agpl-3.0.html"),
                        (
                            "Сообщить об ошибке",
                            "https://github.com/aeviww/yandex-music-client/issues",
                        ),
                    ] {
                        if pill(ui, title, false) {
                            let _ = webbrowser::open(url);
                        }
                    }
                });
                ui.add_space(20.);
                let name = self.account_display_name().to_owned();
                row(ui, "Аккаунт", &name, |ui| {
                    if pill(
                        ui,
                        if self.uid > 0 {
                            "Выйти из аккаунта"
                        } else {
                            "Войти через Яндекс"
                        },
                        false,
                    ) {
                        self.logout()
                    }
                });
            }
        }
    }
}

impl App {
    fn ducking_settings(&mut self, ui: &mut Ui, a: Color32) {
        let s = &mut self.prefs.ducking;
        row(ui, "Приглушать музыку", "", |ui| {
            switch(ui, &mut s.enabled, a)
        });
        if !s.enabled {
            return;
        }
        let status = self.ducking.status();
        ui.ctx().request_repaint_after(Duration::from_millis(100));
        row(ui, "Звук приложения", "", |ui| {
            switch(ui, &mut s.listen_app, a)
        });
        if s.listen_app {
            ui.horizontal(|ui| {
                field(
                    ui,
                    &mut s.application,
                    "Приложение",
                    ui.available_width() - 142.,
                    false,
                );
                ComboBox::from_id_salt("audio-app")
                    .selected_text("Выбрать")
                    .show_ui(ui, |ui| {
                        for name in &status.applications {
                            ui.selectable_value(&mut s.application, name.clone(), name);
                        }
                        if status.applications.is_empty() {
                            ui.label("Нет активных приложений");
                        }
                    });
            });
            ui.add_space(10.);
        }
        row(ui, "Мой микрофон", "", |ui| {
            switch(ui, &mut s.microphone, a)
        });
        row(ui, "Порог срабатывания", "", |ui| {
            ui.add(Slider::new(&mut s.threshold_db, -65..=0).suffix(" дБ"));
        });
        row(ui, "Оставить от громкости", "", |ui| {
            ui.add(Slider::new(&mut s.volume, 0..=100).suffix(" %"));
        });
        row(ui, "Задержка возврата", "", |ui| {
            ui.add(
                Slider::new(&mut s.hold_ms, 50..=5000)
                    .step_by(50.)
                    .suffix(" мс"),
            );
        });
        ui.add_space(6.);
        if let Some(error) = status.error {
            ui.colored_label(Color32::LIGHT_RED, error);
        } else {
            let db = 20. * status.peak.max(0.0001).log10();
            ui.add(
                ProgressBar::new(((db + 65.) / 65.).clamp(0., 1.))
                    .fill(a)
                    .desired_height(5.),
            );
        }
    }
}

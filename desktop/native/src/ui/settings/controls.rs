use super::*;

impl App {
    pub(super) fn controls_for(&mut self, ui: &mut Ui, i: usize, a: Color32, ctx: &Context) {
        if i != 13 {
            self.together.seed_reveal = None;
            self.together.confirm_forget = false;
        }
        match i {
            0 => return self.appearance_page(ui),
            17 => return self.share_settings(ui, a),
            16 => return self.ducking_settings(ui, a),
            15 => return self.update_settings(ui),
            12 => return self.discord_settings(ui),
            13 => return self.together_settings(ui),
            _ => {}
        }
        let p = &mut self.prefs;
        match i {
            2 => {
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
                heading(ui, "Действия с треками");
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
                if sync_pins != p.sync_pins {
                    self.save_prefs();
                    self.load_track_pins();
                }
            }
            3 => {
                label(ui, "Качество звука", 16., true, ink());
                ui.add_space(8.);
                let mut quality = p.quality.clone();
                let selected = settings_quality(ui, &mut quality);
                heading(ui, "Очередь");
                row(
                    ui,
                    "Автопереход",
                    "Включать следующий трек после завершения текущего.",
                    |ui| switch(ui, &mut p.autoplay, a),
                );
                row(ui, "Пропускать нелюбимые треки", "Пропускать треки, отмеченные как «Не нравится».", |ui| switch(ui, &mut p.auto_skip_disliked, a));
                row(ui, "Подрезать тишину в конце трека", "Переходить дальше, обнаружив длительную тишину в конце дорожки.", |ui| switch(ui, &mut p.trim_silence, a));
                settings_card(ui, |ui| {
                    label(ui, "Когда очередь закончилась", 13., true, ink());
                    label(ui, "Можно остановиться, начать сначала или продолжить похожей музыкой.", 12., false, ink_dim());
                    ui.add_space(6.);
                    ui.horizontal_wrapped(|ui| {
                        for (mode, caption) in [(preferences::QueueEnd::Stop, "Остановиться"), (preferences::QueueEnd::Repeat, "Повторить сначала"), (preferences::QueueEnd::Wave, "Включить Мою волну")] {
                            if pill(ui, caption, p.queue_end == mode) { p.queue_end = mode; }
                        }
                    });
                });
                heading(ui, "Фильтры");
                settings_card(ui, |ui| {
                    label(ui, "Треки, созданные ИИ", 13., true, ink());
                    label(ui, "Их помечает открытая база Slopless.", 12., false, ink_dim());
                    ui.add_space(6.);
                    ui.horizontal_wrapped(|ui| {
                        for (mode, caption) in [(preferences::AiAction::None, "Ничего не делать"), (preferences::AiAction::Skip, "Пропускать"), (preferences::AiAction::Dislike, "Ставить дизлайк и пропускать")] {
                            if pill(ui, caption, p.ai_action == mode) { p.ai_action = mode; }
                        }
                    });
                });
                let before = p.censor;
                let mut retry_censor = false;
                let mut replace = false;
                row(
                    ui,
                    "Версии без цензуры",
                    "Если в каталоге FckCensor есть исходная запись, играет она.",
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
                        label(ui, format!("В каталоге FckCensor {}", crate::ui::shelves::track_count(n as i64)), 12., false, ink_dim());
                    } else if let Some(error) = media::censor_error() {
                        ui.add(
                            Label::new(
                                RichText::new(format!("Каталог FckCensor не загрузился: {error}"))
                                    .color(danger())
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
                ui.add_space(8.);
                if self.uid != 0 {
                    row(ui, "Заменить в плейлистах", "Найти треки с цензурой и поставить вместо них исходные.", |ui| {
                        replace = pill(ui, "Найти треки", false);
                    });
                }
                if replace {
                    self.start_replacements(None);
                }
                if let Some(key) = selected {
                    self.change_quality(key);
                }
                if changed {
                    self.save_prefs();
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
                            let size = vec2(20., 165.);
                            if ui
                                .add_sized(
                                    size,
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
                let path = p.folder.clone();
                let mut chosen = None;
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
                            chosen = rfd::FileDialog::new().pick_folder();
                        }
                    },
                );
                heading(ui, "Кеш");
                row(
                    ui,
                    "Обложки в памяти",
                    "Больше обложек — быстрее прокрутка, но выше расход памяти.",
                    |ui| {
                        filled_slider(ui, Slider::new(&mut p.cache_size, 48..=300));
                    },
                );
                row(
                    ui,
                    "Очистить кеш",
                    &format!("Сейчас в памяти обложек: {}.", self.images.len()),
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
                if let Some(path) = chosen {
                    self.scan(path.to_string_lossy().into_owned());
                }
            }
            10 => {
                row(
                    ui,
                    "Горячие клавиши",
                    "Управление в окне приложения.",
                    |ui| switch(ui, &mut p.shortcuts, a),
                );
                row(ui, "Шаг перемотки", "За одно нажатие клавиши.", |ui| {
                    filled_slider(ui, Slider::new(&mut p.seek_seconds, 1..=60).suffix(" с"));
                });
                row(ui, "Шаг громкости", "За одно нажатие клавиши.", |ui| {
                    filled_slider(ui, Slider::new(&mut p.volume_percent, 1..=100).suffix(" %"));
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
                            danger(),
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
                let previous_privacy = p.hide_account;
                row(ui, "Скрывать никнейм аккаунта", "Не показывать имя и логин Яндекс Музыки в интерфейсе.", |ui| switch(ui, &mut p.hide_account, a));
                note(ui, "Чтобы скрыть отдельный плейлист, нажми на него правой кнопкой мыши и выбери «Скрыть». Скрытые плейлисты остаются внизу коллекции; данные в Яндекс Музыке не меняются.");
                let privacy_changed = previous_privacy != p.hide_account;
                heading(ui, "Аналитика");
                let mut analytics_changed = false;
                if analytics::available() {
                    let before = p.analytics.consent == Some(true);
                    let mut enabled = before;
                    row(ui, "Делиться статистикой", "Помогает понять, сколько людей пользуется mashiro и какими возможностями.", |ui| switch(ui, &mut enabled, a));
                    if enabled != before {
                        analytics_changed = self.analytics.set_consent(&mut p.analytics, enabled);
                    }
note(ui, "На analytics.aevi.lol отправляются только события: запуск, начало воспроизведения, «Моя волна» и открытие текста песни, каждое один раз за запуск. Вместе с ними уходят версия приложения и случайный номер установки. Названия треков и данные аккаунта не передаются. Если отключить статистику, номер удалится с компьютера.");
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
                    ui.add_space(8.);
                    ui.vertical(|ui| {
                        ui.add_space(4.);
                        label(ui, "mashiro", 18., true, ink());
                        label(
                            ui,
                            format!("Версия {}. Неофициальный клиент Яндекс Музыки.", env!("CARGO_PKG_VERSION")),
                            13.,
                            false,
                            ink_dim(),
                        );
                    });
                });
                ui.add_space(16.);
                ui.horizontal_wrapped(|ui| {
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
                row(ui, "Сайт mashiro", "Каталог тем, публикация своих и профиль.", |ui| {
                    let origin = crate::web_login::site_origin();
                    if pill(ui, "Войти на сайте", false) {
                        let _ = webbrowser::open(&format!("{origin}/?login=app"));
                    }
                    if pill(ui, "Открыть", false) {
                        let _ = webbrowser::open(origin);
                    }
                });
                row(ui, "Сбросить настройки", "Твои темы, закрепления и история останутся.", |ui| {
                    if pill(ui, "Сбросить…", false) {
                        self.view.reset = true;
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
                            note(ui, "Сейчас ничего не звучит");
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
            error_text(ui, &error);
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

fn settings_quality(ui: &mut Ui, quality: &mut String) -> Option<&'static str> {
    const OPTIONS: [(&str, &str); 4] = [
        ("low", "Экономное"),
        ("normal", "Обычное"),
        ("high", "Высокое"),
        ("lossless", "Без потерь"),
    ];
    let mut current = OPTIONS.iter().position(|(key, _)| key == quality);
    let options = [0, 1, 2, 3].map(|i| (Some(i), OPTIONS[i].1));
    segments(ui, &mut current, &options).then(|| OPTIONS[current.unwrap_or(0)].0)
}

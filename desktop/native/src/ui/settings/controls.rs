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
                    row(ui, "Заменить в плейлистах", "Найти в своих списках треки из каталога FckCensor и заменить их версиями без цензуры.", |ui| {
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
                let previous_privacy = (p.hide_account, p.hide_avatar, p.custom_name.clone());
                heading(ui, "Как я выгляжу в приложении");
                row(ui, "Отображаемый ник", "Пустое поле вернёт имя аккаунта.", |ui| {
                    let width = ui.available_width().clamp(125., 220.);
                    super::super::input(ui, &mut p.custom_name, "Имя аккаунта", vec2(width, 34.), false);
                    if p.custom_name.chars().count() > 32 {
                        p.custom_name = p.custom_name.chars().take(32).collect();
                    }
                });
                row(ui, "Скрывать имя аккаунта", if p.custom_name.trim().is_empty() { "Вместо имени будет слово «Аккаунт»." } else { "Сейчас показано имя из поля выше." }, |ui| switch(ui, &mut p.hide_account, a));
                row(ui, "Скрывать аватар", "Не показывать и не загружать картинку аккаунта.", |ui| switch(ui, &mut p.hide_avatar, a));
                note(ui, "Чтобы скрыть отдельный плейлист, нажми на него правой кнопкой мыши и выбери «Скрыть». Скрытые плейлисты остаются внизу коллекции; данные в Яндекс Музыке не меняются.");
                let privacy_changed = previous_privacy != (p.hide_account, p.hide_avatar, p.custom_name.clone());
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
                self.social_settings(ui);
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
                        ("aevi", "https://github.com/aeviww"),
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
                let person = self.site_person();
                let description = person.map_or_else(
                    || "Профиль, друзья и каталог тем.".into(),
                    |person| format!("Привязан профиль @{}", person.handle),
                );
                let (action, path) = if person.is_some() {
                    ("Открыть профиль", "/profile")
                } else if self.uid > 0 {
                    ("Связать с сайтом", "/?connect=app")
                } else {
                    ("Открыть сайт", "/")
                };
                row(ui, "Сайт mashiro", &description, |ui| {
                    if self.social.linking {
                        ui.spinner();
                        ui.label("Привязываем приложение…");
                    } else if pill(ui, action, false) {
                        if path == "/?connect=app" {
                            self.open_site_pairing(path);
                        } else {
                            let _ = webbrowser::open(&format!("{}{path}", crate::web_login::site_origin()));
                        }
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
        row(ui, "Приглушать музыку", "Когда кто-то говорит в звонке, музыка сама становится тише.", |ui| {
            switch(ui, &mut s.enabled, a)
        });
        if !s.enabled {
            return;
        }
        let status = self.ducking.status();
        ui.ctx().request_repaint_after(Duration::from_millis(50));
        let mut preview = false;
        ui.add_space(4.);
        settings_card(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.;
            ui.horizontal(|ui| {
                let (dot, _) = ui.allocate_exact_size(vec2(12., 20.), Sense::hover());
                ui.painter().circle_filled(dot.center(), 4., if status.active { a } else { track() });
                label(
                    ui,
                    if status.active { "Музыка приглушена" } else { "Жду голос" },
                    14.,
                    true,
                    ink(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    preview = pill(ui, "Проверить", false);
                });
            });
            threshold_meter(ui, &mut s.threshold_db, status.peak, status.active, a);
            note(ui, "Полоса показывает звук выбранных источников. Передвинь метку: музыка станет тише, когда полоса её перейдёт.");
        });
        if let Some(error) = &status.error {
            ui.add_space(4.);
            error_text(ui, error);
        }
        heading(ui, "На что реагировать");
        row(ui, "Мой микрофон", "Когда говоришь ты сам. Windows покажет, что микрофон используется.", |ui| {
            switch(ui, &mut s.microphone, a)
        });
        if s.microphone && status.microphones.len() > 1 {
            row(ui, "Какой микрофон", "", |ui| {
                let shown = if s.microphone_name.is_empty() { "По умолчанию" } else { &s.microphone_name };
                ComboBox::from_id_salt("ducking-microphone")
                    .selected_text(shown.to_owned())
                    .width(200.)
                    .truncate()
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut s.microphone_name, String::new(), "По умолчанию");
                        for name in &status.microphones {
                            ui.selectable_value(&mut s.microphone_name, name.clone(), name);
                        }
                    });
            });
        }
        row(ui, "Звук программ", "Голоса собеседников в звонке, видео или игра.", |ui| {
            switch(ui, &mut s.listen_app, a)
        });
        if s.listen_app {
            row(ui, "Любая программа", "Приглушать от каждого звука на компьютере, кроме mashiro.", |ui| {
                switch(ui, &mut s.any_app, a)
            });
        }
        if s.listen_app && !s.any_app {
            settings_card(ui, |ui| {
                let mut toggled = None;
                // Chosen programs stay in the list while they are closed.
                let mut names: Vec<(String, Option<f32>)> = s
                    .applications
                    .iter()
                    .filter(|chosen| !status.applications.iter().any(|(name, _)| crate::ducking::matches_app(name, chosen)))
                    .map(|name| (name.clone(), None))
                    .collect();
                names.extend(status.applications.iter().map(|(name, peak)| (name.clone(), Some(*peak))));
                for (name, peak) in &names {
                    if app_row(ui, name, *peak, s.chosen(name), a) {
                        toggled = Some(name.clone());
                    }
                }
                if status.applications.is_empty() {
                    note(ui, "Сейчас ни одна программа не выводит звук. Зайди в звонок, и она появится здесь.");
                }
                if let Some(name) = toggled {
                    s.toggle(&name);
                }
                ui.add_space(6.);
                let id = Id::new("ducking-app-name");
                let mut name = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_default();
                ui.horizontal(|ui| {
                    let width = (ui.available_width() - 104.).max(80.);
                    let response = field(ui, &mut name, "Название программы, например Telegram", width, false);
                    let enter = response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    if (outline_button(ui, "Добавить", 94.) || enter) && !name.trim().is_empty() {
                        if !s.chosen(name.trim()) {
                            s.applications.push(name.trim().into());
                        }
                        name.clear();
                    }
                });
                ui.data_mut(|d| d.insert_temp(id, name));
            });
        }
        heading(ui, "Как приглушать");
        row(ui, "Громкость во время разговора", "Доля от обычной громкости. 0 % выключает музыку совсем.", |ui| {
            filled_slider(ui, Slider::new(&mut s.volume, 0..=100).suffix(" %"));
        });
        row(ui, "Плавность", "Как быстро музыка стихает и возвращается.", |ui| {
            let mut speed = match s.attack_ms {
                0..=50 => 0,
                51..=150 => 1,
                _ => 2,
            };
            if segments(ui, &mut speed, &[(0, "Резко"), (1, "Обычно"), (2, "Плавно")]) {
                (s.attack_ms, s.release_ms) = [(30, 200), (80, 500), (300, 1400)][speed];
            }
        });
        row(ui, "Пауза перед возвратом", "Сколько ждать тишины, чтобы музыка не прыгала между словами.", |ui| {
            let mut seconds = s.hold_ms as f32 / 1000.;
            if filled_slider(
                ui,
                Slider::new(&mut seconds, 0.1..=5.).step_by(0.1).fixed_decimals(1).suffix(" с"),
            )
            .changed()
            {
                s.hold_ms = (seconds * 1000.).round() as u32;
            }
        });
        if preview {
            self.ducking.preview();
        }
    }
}

/// Current loudness with the trigger level on the same scale.
fn threshold_meter(ui: &mut Ui, threshold: &mut i32, peak: f32, active: bool, a: Color32) {
    const LOW: f32 = -65.;
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 34.), Sense::click_and_drag());
    let bar = Rect::from_center_size(r.center(), vec2(r.width() - 16., 10.));
    let at = |db: f32| egui::remap_clamp(db, LOW..=0., bar.x_range());
    if let Some(p) = response.interact_pointer_pos() {
        *threshold = egui::remap_clamp(p.x, bar.x_range(), LOW..=0.).round() as i32;
    }
    if response.has_focus() {
        let step = ui.input(|i| i.num_presses(Key::ArrowRight) as i32 - i.num_presses(Key::ArrowLeft) as i32);
        *threshold = (*threshold + step).clamp(LOW as i32, 0);
    }
    let level = ui.ctx().animate_value_with_time(
        response.id.with("level"),
        crate::ducking::decibels(peak).max(LOW),
        0.08,
    );
    let p = ui.painter();
    p.rect_filled(bar, 5., track());
    let mut fill = bar;
    fill.max.x = at(level);
    p.rect_filled(fill, 5., if active { a } else { blend(track(), a, 0.55) });
    let x = at(*threshold as f32);
    let handle = Rect::from_center_size(pos2(x, bar.center().y), vec2(6., 24.));
    p.rect_filled(handle, 3., ink());
    p.rect_stroke(
        handle,
        3.,
        Stroke::new(2_f32, if response.has_focus() { a } else { surface() }),
        StrokeKind::Outside,
    );
    response.widget_info(|| WidgetInfo::slider(true, f64::from(*threshold), "Порог срабатывания"));
    response
        .on_hover_cursor(CursorIcon::ResizeHorizontal)
        .on_hover_text(format!("Порог: {threshold} дБ"));
}

/// One program: a tick, its name and how loud it is right now.
fn app_row(ui: &mut Ui, name: &str, peak: Option<f32>, chosen: bool, a: Color32) -> bool {
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 38.), Sense::click());
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(r, studio::corners().rows, surface_hover());
    }
    let tick = Rect::from_center_size(r.left_center() + vec2(19., 0.), Vec2::splat(18.));
    if chosen {
        ui.painter().rect_filled(tick, 5., a);
        ui.painter().text(tick.center(), Align2::CENTER_CENTER, CHECK, font(12., false), accent_text(a));
    } else {
        ui.painter().rect_stroke(tick, 5., Stroke::new(1.5_f32, ink_muted()), StrokeKind::Inside);
    }
    ui.painter().text(
        r.left_center() + vec2(40., 0.),
        Align2::LEFT_CENTER,
        name,
        font(13., true),
        if peak.is_some() { ink() } else { ink_dim() },
    );
    if let Some(peak) = peak {
        let bar = Rect::from_center_size(r.right_center() - vec2(52., 0.), vec2(84., 4.));
        let level = egui::remap_clamp(crate::ducking::decibels(peak), -65.0..=0., 0.0..=1.);
        ui.painter().rect_filled(bar, 2., track());
        let mut fill = bar;
        fill.max.x = bar.left() + bar.width() * level;
        ui.painter().rect_filled(fill, 2., if chosen { a } else { ink_dim() });
    } else {
        ui.painter().text(
            r.right_center() - vec2(10., 0.),
            Align2::RIGHT_CENTER,
            "не запущена",
            font(12., false),
            ink_dim(),
        );
    }
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, chosen, name));
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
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

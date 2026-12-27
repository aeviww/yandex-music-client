use super::*;
const SECTIONS: [(&str, &str, &str, &str); 14] = [
    (
        "ОСНОВНОЕ",
        SQUARE,
        "Оформление",
        "Готовая палитра, шрифт и анимации",
    ),
    (
        "",
        SQUARES_FOUR,
        "Интерфейс",
        "Боковая панель, отступы и поиск",
    ),
    (
        "",
        SLIDERS_HORIZONTAL,
        "Поведение",
        "Воспроизведение, синхронизация и фильтры контента",
    ),
    (
        "ПЛЕЕР",
        PLAY_FILL,
        "Плеер",
        "Качество звука и размер панели",
    ),
    ("", SQUARE, "Мини-плеер", "Размер и положение окна"),
    ("", SLIDERS_HORIZONTAL, "Эквалайзер", "Частоты и пресеты"),
    (
        "",
        MICROPHONE_STAGE,
        "Текст песни",
        "Шрифт, выравнивание, караоке, фон и анимации",
    ),
    (
        "БИБЛИОТЕКА",
        QUEUE,
        "Плейлисты",
        "Обложки и список плейлистов",
    ),
    ("", FOLDER_OPEN, "Локальная музыка", "Папка с музыкой"),
    ("", SQUARES_FOUR, "Кеш", "Хранение обложек в памяти"),
    (
        "ПРИЛОЖЕНИЕ",
        GEAR,
        "Горячие клавиши",
        "Управление с клавиатуры",
    ),
    (
        "",
        USER,
        "О проекте",
        "Версия, автор и открытый код клиента",
    ),
    ("", DISCORD, "Discord", "Текущий трек в профиле Discord"),
    (
        "СЕТЬ",
        USER,
        "Слушать вместе",
        "Комнаты в локальной сети и через сервер",
    ),
];
pub(super) fn row(ui: &mut Ui, title: &str, desc: &str, control: impl FnOnce(&mut Ui)) {
    let width = ui.available_width();
    egui::Frame::new()
        .inner_margin(Margin::symmetric(16, 13))
        .fill(SURFACE)
        .corner_radius(ART_RADIUS)
        .show(ui, |ui| {
            ui.set_width((width - 32.).max(1.));
            let copy = |ui: &mut Ui| {
                label(ui, title, 13., true, WHITE);
                ui.add(Label::new(RichText::new(desc).size(12.).color(DIM)).wrap());
            };
            if width < 410. {
                copy(ui);
                ui.add_space(5.);
                ui.with_layout(Layout::right_to_left(Align::Center), control);
            } else {
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        vec2((width * 0.56).min(width - 218.).max(1.), 36.),
                        Layout::top_down(Align::Min),
                        copy,
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), control);
                });
            }
        });
    ui.add_space(5.);
}
pub(super) fn switch(ui: &mut Ui, on: &mut bool, a: Color32) {
    let (r, res) = ui.allocate_exact_size(vec2(38., 22.), Sense::click());
    if res.clicked() {
        *on = !*on;
    }
    let t = ui
        .ctx()
        .animate_bool_with_time(res.id, *on, ui.style().animation_time);
    ui.painter()
        .rect_filled(r, 11., blend(Color32::from_gray(54), a, t));
    ui.painter()
        .circle_filled(r.left_center() + vec2(11. + 16. * t, 0.), 8., WHITE);
    res.on_hover_cursor(CursorIcon::PointingHand);
}
fn slider(ui: &mut Ui, x: &mut f32, lo: f32, hi: f32) {
    ui.add(Slider::new(x, lo..=hi).integer());
}
impl App {
    pub(super) fn transition(&self, seconds: f64) -> f32 {
        if !self.prefs.motion || self.view.entered <= 0. {
            return 1.;
        }
        let t = ((self.ctx.input(|i| i.time) - self.view.entered) / seconds).clamp(0., 1.) as f32;
        if t < 1. {
            self.ctx.request_repaint()
        }
        1. - (1. - t).powi(3)
    }
    pub(crate) fn apply_eq(&self) {
        if let Ok(mut eq) = self.meter.eq.lock() {
            *eq = if self.prefs.eq_on {
                self.prefs.eq
            } else {
                [0; 10]
            }
        }
    }
    pub(super) fn close_settings(&mut self) {
        self.together.seed_reveal = None;
        self.together.seed_input.clear();
        self.together.confirm_forget = false;
        self.save_prefs();
        if let Some((p, t, q)) = self.back.pop() {
            self.query = q;
            self.load(p, &t)
        } else if self.uid == 0 {
            self.load(Page::Local, "Локальная музыка")
        } else {
            self.load(Page::Home, "Главное")
        }
    }
    pub(super) fn settings(&mut self, ctx: &Context) {
        let a = self.accent();
        TopBottomPanel::top("settings_header")
            .exact_height(69.)
            .show_separator_line(false)
            .frame(panel().inner_margin(Margin::symmetric(20, 0)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    icon(ui, GEAR, "Настройки", DIM);
                    label(ui, "Настройки", 15., true, WHITE);
                    let width = ui.available_width();
                    let w = (width - 280.).clamp(230., 440.);
                    drag(ui, ((width - w) / 2. - 65.).max(8.));
                    field(ui, &mut self.filter, "\u{e001}   Найти настройку", w, false);
                    if !self.filter.is_empty() && icon(ui, X, "Очистить поиск", DIM) {
                        self.filter.clear()
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon(ui, X, "Закрыть настройки (Esc)", DIM) {
                            self.close_settings()
                        }
                    });
                });
            });
        let query = self.filter.trim().to_lowercase();
        let hits: Vec<_> = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 13, 12, 10, 11]
            .into_iter()
            .filter(|&i| {
                let (_, _, name, sub) = SECTIONS[i];
                format!("{name} {sub}").to_lowercase().contains(&query)
            })
            .collect();
        if !hits.contains(&self.view.section) {
            if let Some(i) = hits.first() {
                self.view.section = *i
            }
        }
        SidePanel::left("settings_menu")
            .exact_width((ctx.screen_rect().width() * 0.223).clamp(170., 264.))
            .resizable(false)
            .show_separator_line(false)
            .frame(panel().inner_margin(12))
            .show(ctx, |ui| {
                ui.allocate_ui(
                    vec2(ui.available_width(), (ui.available_height() - 53.).max(0.)),
                    |ui| {
                        ScrollArea::vertical().show(ui, |ui| {
                            for &i in &hits {
                                let (group, ico, name, _) = SECTIONS[i];
                                if !group.is_empty() {
                                    ui.add_space(if i == 0 { 5. } else { 15. });
                                    label(ui, format!("    {group}"), 10., true, DIM);
                                    ui.add_space(5.);
                                }
                                let active = self.view.section == i;
                                let (r, res) = ui.allocate_exact_size(
                                    vec2(ui.available_width(), 38.),
                                    Sense::click(),
                                );
                                let t = ctx.animate_bool_with_time(
                                    res.id,
                                    active || res.hovered(),
                                    ui.style().animation_time,
                                );
                                ui.painter().rect_filled(r, 7., ACTIVE.gamma_multiply(t));
                                ui.painter().text(
                                    r.left_center() + vec2(20., 0.),
                                    Align2::CENTER_CENTER,
                                    ico,
                                    font(16., false),
                                    if active { a } else { DIM },
                                );
                                ui.painter().text(
                                    r.left_center() + vec2(42., 0.),
                                    Align2::LEFT_CENTER,
                                    name,
                                    font(13., active),
                                    if active { WHITE } else { DIM },
                                );
                                if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                    self.view.section = i;
                                    self.view.entered = ctx.input(|i| i.time);
                                }
                                if active {
                                    let id = ui.id().with("settings-scroll-section");
                                    if ui.data_mut(|data| data.get_temp::<usize>(id)) != Some(i) {
                                        ui.scroll_to_rect(r, None);
                                        ui.data_mut(|data| data.insert_temp(id, i));
                                    }
                                }
                            }
                            if hits.is_empty() {
                                label(ui, "Ничего не нашлось", 13., false, DIM)
                            }
                        });
                    },
                );
                line(ui);
                ui.add_space(6.);
                if btn(
                    ui,
                    "Сбросить всё",
                    ui.available_width(),
                    36.,
                    SURFACE,
                    Color32::from_rgb(255, 128, 128),
                    12.,
                )
                .clicked()
                {
                    self.view.reset = true
                }
            });
        if self.view.reset {
            Modal::new(Id::new("Сбросить все настройки?"))
                .frame(
                    egui::Frame::new()
                        .fill(Color32::from_rgb(25, 25, 28))
                        .corner_radius(16.)
                        .inner_margin(24),
                )
                .show(ctx, |ui| {
                    ui.set_width(360.);
                    label(ui, "Сбросить все настройки?", 20., true, WHITE);
                    ui.add_space(10.);
                    ui.label("История и локальная музыка сохранятся.");
                    ui.horizontal(|ui| {
                        if pill(ui, "Отмена", false) {
                            self.view.reset = false
                        }
                        if pill(ui, "Сбросить", true) {
                            let p = &mut self.prefs;
                            *p = Prefs {
                                stats: std::mem::take(&mut p.stats),
                                history: std::mem::take(&mut p.history),
                                pinned_tracks: std::mem::take(&mut p.pinned_tracks),
                                pending_queue_playlists: std::mem::take(
                                    &mut p.pending_queue_playlists,
                                ),
                                queue_device: std::mem::take(&mut p.queue_device),
                                folder: p.folder.clone(),
                                ..Default::default()
                            };
                            self.apply_eq();
                            self.volume();
                            self.leave_together();
                            self.together.seed_reveal = None;
                            self.together.seed_input.clear();
                            self.together.confirm_forget = false;
                            self.load_track_pins();
                            self.view.reset = false;
                            self.save_prefs();
                        }
                    });
                });
        }
        CentralPanel::default().frame(panel()).show(ctx, |ui| {
            let i = self.view.section;
            let fade = self.transition(0.2);
            ScrollArea::vertical()
                .id_salt(("section", i))
                .show(ui, |ui| {
                    let margin = ((ui.available_width() - 880.) / 2.).max(0.) + 32.;
                    ui.horizontal_top(|ui| {
                        ui.add_space(margin - 6.);
                        ui.vertical(|ui| {
                            ui.set_width((ui.available_width() - margin).max(320.));
                            ui.multiply_opacity(fade);
                            ui.add_space(32. + 4. * (1. - fade));
                            let (_, ico, name, sub) = SECTIONS[i];
                            label(ui, format!("{ico}   {name}"), 22., true, WHITE);
                            ui.add_space(3.);
                            label(ui, sub, 13., false, DIM);
                            ui.add_space(20.);
                            if !self.error.is_empty() {
                                ui.colored_label(Color32::LIGHT_RED, &self.error);
                            }
                            if hits.is_empty() {
                                return;
                            }
                            self.controls_for(ui, i, a, ctx);
                        });
                    });
                });
        });
    }
    #[cfg(windows)]
    fn global_key_editor(&mut self, ui: &mut Ui, a: Color32) {
        heading(ui, "Глобальные сочетания");
        ui.label(
            RichText::new(
                "Нажми на сочетание, затем нужные клавиши. Правый клик — убрать. Esc — отмена.",
            )
            .size(11.5)
            .color(DIM),
        );
        if !self.view.keys.capture_error.is_empty() {
            ui.colored_label(Color32::LIGHT_RED, &self.view.keys.capture_error);
        }
        if pill(ui, "Вернуть стандартные", false) {
            self.prefs.global_bindings = hotkeys::defaults();
            self.view.keys.capture = None;
            self.view.keys.capture_error.clear();
            self.save_prefs();
        }
        for (i, title) in hotkeys::ACTIONS.iter().enumerate() {
            ui.push_id(("global-key", i), |ui| {
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), 40.),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        let capture = self.view.keys.capture == Some(i);
                        let text = if capture {
                            "Нажми клавиши…".into()
                        } else {
                            self.prefs.global_bindings[i]
                                .map(|b| b.label())
                                .unwrap_or("Не назначено".into())
                        };
                        let left = (ui.available_width() - 222.).max(1.);
                        ui.add_sized(
                            vec2(left, 24.),
                            Label::new(RichText::new(*title).font(font(13., true)).color(WHITE))
                                .truncate(),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let menu = btn(ui, DOTS_THREE, 30., 30., SURFACE, DIM, 16.);
                            let id = menu.id.with("media-presets");
                            if menu.clicked() {
                                ui.memory_mut(|m| m.toggle_popup(id));
                            }
                            egui::popup::popup_below_widget(
                                ui,
                                id,
                                &menu,
                                egui::PopupCloseBehavior::CloseOnClick,
                                |ui| {
                                    for b in hotkeys::presets() {
                                        if pill(ui, &b.label(), false) {
                                            self.set_global_binding(i, Some(b));
                                            ui.memory_mut(|m| m.close_popup());
                                        }
                                    }
                                    if pill(ui, "Убрать", false) {
                                        self.set_global_binding(i, None);
                                        ui.memory_mut(|m| m.close_popup());
                                    }
                                },
                            );
                            let r = btn(
                                ui,
                                &text,
                                174.,
                                30.,
                                ACTIVE,
                                if capture { a } else { WHITE },
                                12.,
                            );
                            if r.clicked() {
                                self.view.keys.capture = Some(i);
                                self.view.keys.capture_error.clear();
                                ui.memory_mut(|m| m.surrender_focus(r.id));
                                ui.ctx().request_repaint();
                            }
                            if r.secondary_clicked() {
                                self.set_global_binding(i, None);
                            }
                        });
                    },
                );
                line(ui);
            });
        }
    }
    fn controls_for(&mut self, ui: &mut Ui, i: usize, a: Color32, ctx: &Context) {
        if i != 13 {
            self.together.seed_reveal = None;
            self.together.confirm_forget = false;
        }
        match i {
            12 => return self.discord_settings(ui),
            13 => return self.together_settings(ui),
            _ => {}
        }
        let p = &mut self.prefs;
        match i {
            0 => {
                heading(ui, "Шрифт приложения");
                label(
                    ui,
                    "Меняет шрифт во всём интерфейсе: меню, списки, плеер и настройки.",
                    12.,
                    false,
                    DIM,
                );
                ui.add_space(8.);
                let choices = [
                    ("Onest", ""),
                    ("Golos Text", "golos"),
                    ("Manrope", "manrope"),
                    ("JetBrains Mono", "jetbrains"),
                    ("Pixelify Sans", "pixelify"),
                ];
                for (row, items) in choices.chunks(3).enumerate() {
                    ui.columns(3, |cols| {
                        for (j, (title, key)) in items.iter().enumerate() {
                            let col = &mut cols[j];
                            let index = 3 * row + j;
                            let (r, res) = col.allocate_exact_size(
                                vec2(col.available_width(), 76.),
                                Sense::click(),
                            );
                            col.painter().rect_filled(
                                r,
                                8.,
                                if res.hovered() { ACTIVE } else { SURFACE },
                            );
                            col.painter().rect_stroke(
                                r,
                                8.,
                                (1., if index == p.app_font { a } else { LINE }),
                                StrokeKind::Inside,
                            );
                            col.painter().text(
                                r.min + vec2(12., 12.),
                                Align2::LEFT_TOP,
                                title,
                                font(12., true),
                                DIM,
                            );
                            let family = if key.is_empty() {
                                FontFamily::Proportional
                            } else {
                                FontFamily::Name((*key).into())
                            };
                            col.painter()
                                .with_clip_rect(r.intersect(col.clip_rect()))
                                .text(
                                    r.min + vec2(12., 38.),
                                    Align2::LEFT_TOP,
                                    if r.width() < 200. && *key == "jetbrains" {
                                        "Моя волна"
                                    } else {
                                        "Моя волна · 01:23"
                                    },
                                    FontId::new(16., family),
                                    WHITE,
                                );
                            if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                p.app_font = index
                            }
                        }
                    });
                }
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
                row(
                    ui,
                    "Локальная музыка",
                    "Показывать раздел в боковой панели.",
                    |ui| switch(ui, &mut p.show_local, a),
                );
            }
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
                row(
                    ui,
                    "Автопереход",
                    "Включать следующий трек после завершения текущего.",
                    |ui| switch(ui, &mut p.autoplay, a),
                );
                row(
                    ui,
                    "История прослушиваний",
                    "Сохранять статистику на этом компьютере.",
                    |ui| switch(ui, &mut p.track_stats, a),
                );
                let sync = (p.sync_queue, p.sync_pins);
                heading(ui, "Синхронизация с Яндекс Музыкой");
                ui.add_enabled_ui(self.uid != 0, |ui| {
                    row(
                        ui,
                        "Очередь воспроизведения",
                        "Сохраняет текущую очередь и позицию в аккаунте.",
                        |ui| switch(ui, &mut p.sync_queue, a),
                    );
                    row(
                        ui,
                        "Закреплённые треки",
                        "Хранит закрепления в приватном плейлисте. При отключении вернётся локальный список.",
                        |ui| switch(ui, &mut p.sync_pins, a),
                    );
                });
                if p.sync_queue {
                    if let Some(error) = &self.view.queues.sync_error {
                        ui.add(
                            Label::new(
                                RichText::new(format!("Очередь не сохранена: {error}"))
                                    .color(Color32::LIGHT_RED),
                            )
                            .wrap(),
                        );
                    }
                }
                heading(ui, "Фильтры контента");
                let before = p.censor;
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
                        label(ui, format!("Каталог: {n} треков"), 12., false, DIM);
                    } else {
                        label(
                            ui,
                            "Каталог загружается при первом запуске трека.",
                            12.,
                            false,
                            DIM,
                        );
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
                let pins_changed = sync.1 != p.sync_pins;
                let queue_changed = sync.0 != p.sync_queue;
                if changed || pins_changed || queue_changed {
                    self.save_prefs();
                }
                if pins_changed {
                    self.load_track_pins();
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
                            label(ui, audio::HZ[k].to_string(), 11., false, DIM);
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
                            media::clear();
                            self.view.playlists_cache.clear();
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
                    ("Перемотка на 5 секунд", "← / J    → / L"),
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
                        label(ui, action, 13., true, WHITE);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            for k in key.rsplit(" + ") {
                                egui::Frame::new()
                                    .fill(ACTIVE)
                                    .inner_margin(Margin::symmetric(10, 5))
                                    .corner_radius(6.)
                                    .show(ui, |ui| label(ui, k, 12., true, WHITE));
                            }
                        });
                    });
                    line(ui);
                }
            }
            _ => {
                ui.horizontal(|ui| {
                    ui.image((self.logo.id(), Vec2::splat(56.)));
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            label(ui, "mashiro", 18., true, WHITE);
                            label(ui, "PRE-RELEASE", 10., true, a);
                        });
                        label(
                            ui,
                            "Неофициальный десктоп-клиент Яндекс Музыки",
                            12.,
                            false,
                            DIM,
                        );
                        label(
                            ui,
                            format!("{}  ·  noweb  ·  Rust / egui", env!("CARGO_PKG_VERSION")),
                            13.,
                            false,
                            DIM,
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
                let name = self.name.clone();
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

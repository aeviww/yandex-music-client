mod controls;

use super::*;
const SECTIONS: [(&str, &str, &str, &str); 18] = [
    (
        "ОСНОВНОЕ",
        PALETTE,
        "Оформление",
        "Готовая палитра, шрифт и анимации",
    ),
    ("", LAYOUT, "Интерфейс", "Боковая панель, отступы и поиск"),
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
        "Качество звука, громкость и размер панели",
    ),
    (
        "",
        PICTURE_IN_PICTURE,
        "Мини-плеер",
        "Размер и положение окна",
    ),
    ("", WAVEFORM, "Эквалайзер", "Частоты и пресеты"),
    (
        "",
        MICROPHONE_STAGE,
        "Текст песни",
        "Шрифт, выравнивание, караоке, фон и анимации",
    ),
    (
        "БИБЛИОТЕКА",
        PLAYLIST,
        "Плейлисты",
        "Обложки и список плейлистов",
    ),
    ("", FOLDER_OPEN, "Локальная музыка", "Папка с музыкой"),
    ("", HARD_DRIVES, "Кеш", "Хранение обложек в памяти"),
    (
        "ПРИЛОЖЕНИЕ",
        KEYBOARD,
        "Горячие клавиши",
        "Управление с клавиатуры",
    ),
    (
        "",
        INFO,
        "О проекте",
        "Версия, автор и открытый код клиента",
    ),
    ("", DISCORD, "Discord", "Текущий трек в профиле Discord"),
    (
        "СЕТЬ",
        USERS_THREE,
        "Слушать вместе",
        "Комнаты в локальной сети и через сервер",
    ),
    ("", USER, "Приватность и статистика", "Никнейм, логин, плейлисты, локальная статистика и анонимная аналитика"),
    ("", DOWNLOAD_SIMPLE, "Обновления", "Автообновления и ветка релизов"),
    ("", SPEAKER_HIGH, "Приглушение", "Приложение и микрофон"),
    ("", LINK_SIMPLE, "Поделиться", "Ссылка Яндекс Музыки или MP3 на сервере"),
];
pub(super) fn settings_card(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(surface())
        .stroke(Stroke::new(1_f32, divider()))
        .corner_radius(studio::corners().cards)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            content(ui);
        });
}

pub(super) fn row(ui: &mut Ui, title: &str, desc: &str, control: impl FnOnce(&mut Ui)) {
    let width = ui.available_width();
    egui::Frame::new()
        .inner_margin(Margin::symmetric(16, 13))
        .fill(surface())
        .corner_radius(studio::corners().cards)
        .show(ui, |ui| {
            ui.set_width((width - 32.).max(1.));
            let copy = |ui: &mut Ui| {
                label(ui, title, 13., true, ink());
                if !desc.is_empty() {
                    ui.add(Label::new(RichText::new(desc).size(12.).color(ink_dim())).wrap());
                }
            };
            if width < 410. {
                copy(ui);
                ui.add_space(5.);
                ui.with_layout(Layout::right_to_left(Align::Center), control);
            } else {
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        vec2((width * 0.56).min(width - 218.).max(1.), if desc.is_empty() { 20. } else { 36. }),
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
        .circle_filled(r.left_center() + vec2(11. + 16. * t, 0.), 8., ink());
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
        if self.studio.editing {
            if !self.studio.cancel_dialog() {
                self.studio.editing=false;
                self.save_prefs();
            }
            return;
        }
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
        if self.studio.editing {
            CentralPanel::default().frame(panel().inner_margin(Margin::symmetric(24,18))).show(ctx,|ui| self.studio_editor(ui));
            return;
        }
        TopBottomPanel::top("settings_header")
            .exact_height(69.)
            .show_separator_line(false)
            .frame(panel().inner_margin(Margin::symmetric(20, 0)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let title = ui.add(
                        Label::new(
                            RichText::new(format!("{GEAR}  Настройки"))
                                .font(font(15., true))
                                .color(ink()),
                        )
                        .sense(Sense::click_and_drag()),
                    );
                    drag_response(&title);
                    let width = ui.available_width();
                    let w = (width - 280.).clamp(230., 440.);
                    drag(ui, ((width - w) / 2. - 65.).max(8.));
                    field(ui, &mut self.filter, "\u{e001}   Найти настройку", w, false);
                    if !self.filter.is_empty() && icon(ui, X, "Очистить поиск", ink_dim())
                    {
                        self.filter.clear()
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon(ui, X, "Закрыть настройки (Esc)", ink_dim()) {
                            self.close_settings()
                        }
                        let free = ui.available_width();
                        if free > 1. {
                            drag(ui, free);
                        }
                    });
                });
            });
        let query = self.filter.trim().to_lowercase();
        let hits: Vec<_> = [0, 1, 2, 14, 3, 16, 4, 5, 6, 7, 8, 9, 13, 12, 17, 10, 15, 11]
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
                                    label(ui, format!("    {group}"), 10., true, ink_dim());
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
                                ui.painter()
                                    .rect_filled(r, 7., surface_hover().gamma_multiply(t));
                                ui.painter().text(
                                    r.left_center() + vec2(20., 0.),
                                    Align2::CENTER_CENTER,
                                    ico,
                                    font(16., false),
                                    if active { a } else { ink_dim() },
                                );
                                let text_color = if active { ink() } else { ink_dim() };
                                let mut text = egui::text::LayoutJob::simple_singleline(
                                    name.to_owned(), font(13., active), text_color,
                                );
                                text.wrap.max_width = (r.width() - 48.).max(1.);
                                text.wrap.max_rows = 1;
                                text.wrap.break_anywhere = true;
                                let galley = ui.painter().layout_job(text);
                                ui.painter().galley(
                                    r.left_center() + vec2(42., -galley.size().y / 2.),
                                    galley,
                                    text_color,
                                );
                                if res.on_hover_text(name).on_hover_cursor(CursorIcon::PointingHand).clicked() {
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
                                label(ui, "Ничего не нашлось", 13., false, ink_dim())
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
                    surface(),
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
                    label(ui, "Сбросить все настройки?", 20., true, ink());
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
                                analytics: std::mem::take(&mut p.analytics),
                                ..Default::default()
                            };
                            self.studio.reset();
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
                            label(ui, format!("{ico}   {name}"), 22., true, ink());
                            ui.add_space(3.);
                            label(ui, sub, 13., false, ink_dim());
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
            .color(ink_dim()),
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
                            Label::new(RichText::new(*title).font(font(13., true)).color(ink()))
                                .truncate(),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let menu = btn(ui, DOTS_THREE, 30., 30., surface(), ink_dim(), 16.);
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
                                surface_hover(),
                                if capture { a } else { ink() },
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
}

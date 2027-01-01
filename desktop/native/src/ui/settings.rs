mod controls;

use super::*;
/// Group title, icon, name and description. Sections are addressed by index.
type Section = (&'static str, &'static str, &'static str);
fn section(id: usize) -> Section {
    match id {
        0 => (PALETTE, "Оформление", "Темы, цвета, шрифт и расположение панелей"),
        2 => (SLIDERS_HORIZONTAL, "Общие", "Запуск, окно и синхронизация"),
        3 => (PLAY_FILL, "Воспроизведение", "Качество, переходы между треками и фильтры"),
        4 => (PICTURE_IN_PICTURE, "Мини-плеер", "Размер и поведение маленького окна"),
        5 => (WAVEFORM, "Эквалайзер", "Частоты и готовые настройки"),
        6 => (MICROPHONE_STAGE, "Текст песни", "Шрифт, выравнивание, фон и анимации"),
        7 => (FOLDER_OPEN, "Библиотека и кеш", "Музыка с компьютера и хранение обложек"),
        10 => (KEYBOARD, "Горячие клавиши", "Управление с клавиатуры"),
        12 => (DISCORD, "Discord", "Текущий трек в профиле Discord"),
        13 => (USERS_THREE, "Слушать вместе", "Одна музыка на всех, через сервер или локальную сеть"),
        14 => (USER, "Приватность", "Что видно на экране, статистика и аналитика"),
        15 => (DOWNLOAD_SIMPLE, "Обновления", "Автообновления и ветка релизов"),
        16 => (SPEAKER_HIGH, "Приглушение", "Тише, когда кто-то говорит"),
        17 => (LINK_SIMPLE, "Поделиться", "Ссылка Яндекс Музыки или MP3 на сервере"),
        _ => (INFO, "О приложении", "Версия, аккаунт и сайт"),
    }
}
const GROUPS: [(&str, &[usize]); 4] = [
    ("Приложение", &[0, 2, 10, 15]),
    ("Музыка", &[3, 5, 16, 4, 6, 7]),
    ("Общение", &[13, 17, 12]),
    ("Аккаунт", &[14, 11]),
];

use studio::Tab;
/// Settings that can be found by name. The title matches the row it leads to.
const INDEX: &[(usize, Option<Tab>, &str, &str)] = &[
    (0, Some(Tab::Themes), "Темы", "тёмная светлая готовая своя импорт палитра"),
    (0, Some(Tab::Themes), "Акцент", "цвет кнопок розовый"),
    (0, Some(Tab::Catalog), "Каталог тем", "сайт сообщество установить скачать"),
    (0, Some(Tab::Colors), "Фон", "цвет background"),
    (0, Some(Tab::Colors), "Текст", "цвет букв"),
    (0, Some(Tab::Colors), "Подбирать оттенки панелей", "цвет карточки наведение"),
    (0, Some(Tab::Text), "Шрифт", "onest golos manrope свой"),
    (0, Some(Tab::Text), "Масштаб интерфейса", "крупнее мельче zoom размер"),
    (0, Some(Tab::Text), "Отступы страницы", "поля край"),
    (0, Some(Tab::Text), "Углы", "скругление круглые прямые"),
    (0, Some(Tab::Text), "Анимации", "движение переходы эффекты"),
    (0, Some(Tab::Panels), "Вид", "боковая панель меню значки"),
    (0, Some(Tab::Panels), "Ширина", "боковая панель меню"),
    (0, Some(Tab::Panels), "Строка поиска", "верхняя панель"),
    (0, Some(Tab::Panels), "Плейлисты в меню", "боковая панель"),
    (0, Some(Tab::Panels), "Обложки плейлистов", "боковая панель"),
    (0, Some(Tab::Player), "Форма шкалы", "волна дуга спектр прогресс"),
    (0, Some(Tab::Player), "Положение шкалы", "прогресс таймлайн"),
    (0, Some(Tab::Player), "Громкость", "проценты ползунок"),
    (0, Some(Tab::Player), "Высота", "нижняя панель плеер"),
    (0, Some(Tab::Images), "Фон окна", "обои картинка gif изображение"),
    (2, None, "Закрывать в трей", "окно свернуть фон"),
    (2, None, "Восстанавливать очередь после запуска", "сессия запуск"),
    (2, None, "Копирование трека", "буфер артист название"),
    (2, None, "Отмена действий", "вернуть отложить"),
    (2, None, "Закреплённые треки", "синхронизация яндекс"),
    (3, None, "Качество звука", "lossless битрейт flac"),
    (3, None, "Автопереход", "следующий трек"),
    (3, None, "Когда очередь закончилась", "повтор волна остановить"),
    (3, None, "Пропускать нелюбимые треки", "дизлайк автоскип"),
    (3, None, "Подрезать тишину в конце трека", "пауза"),
    (3, None, "Треки, созданные ИИ", "ai нейросеть slopless пропускать"),
    (3, None, "Версии без цензуры", "fckcensor мат замена"),
    (4, None, "Поверх всех окон", "мини-плеер"),
    (4, None, "Визуализатор", "мини-плеер анимация"),
    (5, None, "Эквалайзер", "басы частоты звук"),
    (6, None, "Текст песни", "караоке перевод слова"),
    (7, None, "Папка с музыкой", "локальные файлы mp3 flac"),
    (7, None, "Обложки в памяти", "кеш хранение"),
    (7, None, "Очистить кеш", "место память"),
    (10, None, "Горячие клавиши", "сочетания клавиатура"),
    (10, None, "Шаг перемотки", "секунды"),
    (10, None, "Шаг громкости", "проценты"),
    (10, None, "Глобальные горячие клавиши", "медиа клавиши"),
    (12, None, "Discord", "статус rich presence"),
    (16, None, "Приглушать музыку", "ducking тише голос звонок"),
    (16, None, "Мой микрофон", "приглушение говорить"),
    (16, None, "Звук программ", "приглушение discord telegram zoom звонок"),
    (16, None, "Громкость во время разговора", "приглушение тише"),
    (16, None, "Плавность", "приглушение резко"),
    (16, None, "Пауза перед возвратом", "приглушение задержка"),
    (13, None, "Слушать вместе", "комната друзья совместное чат код интернет"),
    (13, None, "Создать комнату", "код пригласить сервер релей"),
    (13, None, "Войти к другу", "код подключиться присоединиться"),
    (13, None, "Приглашения от друзей", "уведомления позвать комната заглушить"),
    (13, None, "Не беспокоить", "уведомления приглашения пауза тишина"),
    (14, None, "Отображаемый ник", "моё имя никнейм ник приватность сменить"),
    (14, None, "Скрывать имя аккаунта", "никнейм логин приватность"),
    (14, None, "Скрывать аватар", "картинка фото профиль приватность"),
    (14, None, "Один аккаунт с сайтом", "связать mashiro аватар ник вход"),
    (14, None, "История прослушиваний", "статистика"),
    (14, None, "Профиль на сайте", "активность друзья онлайн в сети что играет соцсеть"),
    (14, None, "Невидимка", "скрыть активность профиль"),
    (14, None, "Делиться статистикой", "аналитика"),
    (15, None, "Обновления", "версия beta"),
    (17, None, "Публикация MP3", "ссылка сервер"),
    (11, None, "Аккаунт", "выйти войти яндекс"),
    (11, None, "Сайт mashiro", "themashiro вход профиль"),
    (11, None, "Сбросить настройки", "по умолчанию стандартные"),
];
const JUMP: &str = "settings-jump";

fn find(query: &str) -> Vec<usize> {
    let words: Vec<_> = query.split_whitespace().collect();
    (0..INDEX.len())
        .filter(|&i| {
            let (id, _, title, keys) = INDEX[i];
            let text = format!("{title} {keys} {}", section(id).1).to_lowercase();
            words.iter().all(|word| text.contains(word))
        })
        .collect()
}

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
    let frame = egui::Frame::new()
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
    highlight(ui, title, frame.response.rect);
    ui.add_space(5.);
}
/// Shows where a search result led: scrolls there once and outlines it for a moment.
fn highlight(ui: &Ui, title: &str, rect: Rect) {
    let id = Id::new(JUMP);
    let Some((target, start)) = ui.data(|d| d.get_temp::<(&'static str, f64)>(id)) else {
        return;
    };
    if target != title {
        return;
    }
    let now = ui.input(|i| i.time);
    let start = if start == 0. {
        ui.scroll_to_rect(rect, Some(Align::Center));
        ui.data_mut(|d| d.insert_temp(id, (target, now)));
        now
    } else {
        start
    };
    let left = 1. - ((now - start) / 2.) as f32;
    if left <= 0. {
        ui.data_mut(|d| d.remove::<(&'static str, f64)>(id));
        return;
    }
    ui.painter().rect_stroke(
        rect,
        studio::corners().cards,
        Stroke::new(1.5_f32, accent().gamma_multiply((left * 2.).min(1.))),
        StrokeKind::Inside,
    );
    ui.ctx().request_repaint();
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
        .rect_filled(r, 11., blend(track(), a, t));
    ui.painter()
        .circle_filled(r.left_center() + vec2(11. + 16. * t, 0.), 8., blend(Color32::WHITE, accent_text(a), t));
    if res.has_focus() {
        ui.painter().rect_stroke(r.expand(2.), 13., Stroke::new(1.5_f32, accent()), StrokeKind::Outside);
    }
    res.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, *on, ""));
    res.on_hover_cursor(CursorIcon::PointingHand);
}
fn menu_item(ui: &mut Ui, glyph: &str, name: &str, detail: Option<&str>, active: bool) -> Response {
    let height = if detail.is_some() { 48. } else { 36. };
    let (r, res) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let t = ui.ctx().animate_bool_with_time(
        res.id,
        active || res.hovered() || res.has_focus(),
        ui.style().animation_time,
    );
    let fill = if active { accent().gamma_multiply(0.16) } else { surface_hover() };
    ui.painter()
        .rect_filled(r, studio::corners().rows, fill.gamma_multiply(t));
    ui.painter().text(
        r.left_center() + vec2(20., 0.),
        Align2::CENTER_CENTER,
        glyph,
        font(16., false),
        if active { accent() } else { ink_dim() },
    );
    let text = |text: &str, size: f32, color: Color32, y: f32| {
        let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font(size, false), color);
        job.wrap.max_width = (r.width() - 48.).max(1.);
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        let galley = ui.painter().layout_job(job);
        let at = r.left_center() + vec2(42., y - galley.size().y / 2.);
        ui.painter().galley(at, galley, color);
    };
    let color = if active || detail.is_some() { ink() } else { ink_dim() };
    match detail {
        Some(detail) => {
            text(name, 13., color, -8.);
            text(detail, 11.5, ink_muted(), 9.);
        }
        None => text(name, 13., color, 0.),
    }
    res.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, active, name));
    res.on_hover_cursor(CursorIcon::PointingHand)
}
pub(super) fn slider(ui: &mut Ui, x: &mut f32, lo: f32, hi: f32) {
    filled_slider(ui, Slider::new(x, lo..=hi).integer());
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
        if self.studio.cancel_dialog() {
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
        TopBottomPanel::top("settings_header")
            .exact_height(60.)
            .show_separator_line(false)
            .frame(panel().inner_margin(Margin::symmetric(20, 0)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let title = ui.add(
                        Label::new(
                            RichText::new("Настройки")
                                .font(font(16., true))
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
        let hits = if query.is_empty() { vec![] } else { find(&query) };
        SidePanel::left("settings_menu")
            .exact_width((ctx.screen_rect().width() * 0.223).clamp(180., 264.))
            .resizable(false)
            .show_separator_line(false)
            .frame(panel().inner_margin(12))
            .show(ctx, |ui| {
                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.;
                    if !query.is_empty() {
                        for &i in &hits {
                            let (id, tab, title, _) = INDEX[i];
                            if menu_item(ui, section(id).0, title, Some(section(id).1), false).clicked() {
                                self.open_section(id);
                                if let Some(tab) = tab {
                                    self.studio.tab = tab;
                                }
                                ctx.data_mut(|d| d.insert_temp(Id::new(JUMP), (title, 0_f64)));
                            }
                        }
                        if hits.is_empty() {
                            note(ui, "Ничего не нашлось. Попробуй другое слово.");
                        }
                        return;
                    }
                    for (n, (group, ids)) in GROUPS.iter().enumerate() {
                        ui.add_space(if n == 0 { 2. } else { 16. });
                        ui.horizontal(|ui| {
                            ui.add_space(12.);
                            label(ui, *group, 11.5, false, ink_muted());
                        });
                        ui.add_space(4.);
                        for &id in *ids {
                            let (glyph, name, _) = section(id);
                            let active = self.view.section == id;
                            let response = menu_item(ui, glyph, name, None, active);
                            if active {
                                let key = ui.id().with("settings-scroll-section");
                                if ui.data_mut(|data| data.get_temp::<usize>(key)) != Some(id) {
                                    ui.scroll_to_rect(response.rect, None);
                                    ui.data_mut(|data| data.insert_temp(key, id));
                                }
                            }
                            if response.clicked() {
                                self.open_section(id);
                            }
                        }
                    }
                });
            });
        if self.view.reset {
            let modal = Modal::new(Id::new("reset-settings")).frame(dialog()).show(ctx, |ui| {
                    ui.set_width(360.);
                    label(ui, "Сбросить настройки?", 18., true, ink());
                    ui.add_space(8.);
                    note(ui, "Оформление и поведение станут стандартными. Твои темы, закрепления, история и локальная музыка останутся.");
                    ui.add_space(18.);
                    ui.horizontal(|ui| {
                        if destructive(ui, "Сбросить") {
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
                                my_themes: {
                                    p.store_theme();
                                    std::mem::take(&mut p.my_themes)
                                },
                                catalog_pins: std::mem::take(&mut p.catalog_pins),
                                hidden_playlists: std::mem::take(&mut p.hidden_playlists),
                                sessions: std::mem::take(&mut p.sessions),
                                delays: std::mem::take(&mut p.delays),
                                search_history: std::mem::take(&mut p.search_history),
                                analytics: std::mem::take(&mut p.analytics),
                                updates: std::mem::take(&mut p.updates),
                                social: std::mem::take(&mut p.social),
                                ..Default::default()
                            };
                            p.select_default_theme();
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
                        if secondary(ui, "Отмена") {
                            self.view.reset = false
                        }
                    });
                });
            if modal.should_close() {
                self.view.reset = false;
            }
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
                            let (_, name, sub) = section(i);
                            label(ui, name, 24., true, ink());
                            ui.add_space(2.);
                            label(ui, sub, 13., false, ink_dim());
                            ui.add_space(20.);
                            self.controls_for(ui, i, a, ctx);
                        });
                    });
                });
        });
    }
    pub(super) fn open_section(&mut self, id: usize) {
        self.view.section = id;
        self.view.entered = self.ctx.input(|i| i.time);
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
            error_text(ui, &self.view.keys.capture_error);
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
                        let size = vec2(left, 24.);
                        ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
                            ui.set_min_width(left);
                            label(ui, *title, 13., false, ink());
                        });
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

#[test]
fn search_finds_settings_by_everyday_words() {
    let first = |query: &str| find(query).first().map(|&i| INDEX[i].2);
    assert_eq!(first("обои"), Some("Фон окна"));
    assert_eq!(first("крупнее"), Some("Масштаб интерфейса"));
    assert_eq!(first("lossless"), Some("Качество звука"));
    assert_eq!(first("ерунда"), None);
    for &(id, _, title, _) in INDEX {
        assert!(GROUPS.iter().any(|(_, ids)| ids.contains(&id)), "{title}");
    }
}

use super::{layout::*, tabs::optional_color, *};

fn motion(ui: &mut Ui, name: &str, m: &mut Motion) {
    ui.push_id(name, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(name);
            let values = [
                (Effect::None, "Нет"),
                (Effect::Fade, "Затухание"),
                (Effect::Lift, "Подъём"),
                (Effect::Slide, "Сдвиг"),
                (Effect::Bounce, "Пружина"),
                (Effect::Custom, "Свои кадры"),
            ];
            ComboBox::from_id_salt("fx")
                .width(106.)
                .selected_text(values[m.effect as usize].1)
                .show_ui(ui, |ui| {
                    for (k, v) in values {
                        ui.selectable_value(&mut m.effect, k, v);
                    }
                });
            if m.effect != Effect::None {
                ui.add(DragValue::new(&mut m.ms).range(0..=1200).suffix(" мс"));
                if m.effect != Effect::Custom {
                    ui.add(DragValue::new(&mut m.distance).range(0..=16).suffix(" px"));
                }
            }
        });
        if m.effect == Effect::Custom {
            let mut remove = None;
            for (i, [x, y, alpha]) in m.frames.iter_mut().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("{}", i + 1));
                    ui.add(DragValue::new(x).range(-24..=24).prefix("X "));
                    ui.add(DragValue::new(y).range(-24..=24).prefix("Y "));
                    ui.add(DragValue::new(alpha).range(0..=100).suffix(" %"));
                    if ui.small_button("Удалить").clicked() {
                        remove = Some(i);
                    }
                });
            }
            if let Some(i) = remove {
                m.frames.remove(i);
            }
            if m.frames.len() < 12 && ui.small_button("Добавить кадр").clicked() {
                m.frames.push([0, -4, 100]);
            }
        }
    });
}
fn fonts(ui: &mut Ui, f: &mut u8, size: &mut u8, inherit: bool) {
    ui.horizontal_wrapped(|ui| {
        let title = |n: u8| {
            APP_FONTS
                .get(n.wrapping_sub(1) as usize)
                .map_or("Как в разделе", |v| v.1)
        };
        ComboBox::from_id_salt("font")
            .selected_text(title(*f))
            .show_ui(ui, |ui| {
                for n in 0..=9 {
                    ui.selectable_value(f, n, title(n));
                }
            });
        if inherit {
            let mut on = *size != 0;
            if ui.checkbox(&mut on, "Свой размер").changed() {
                *size = if on { 14 } else { 0 };
            }
        }
        if *size != 0 {
            ui.add(DragValue::new(size).range(10..=24).suffix(" px"));
        }
    });
}
fn panel_controls(ui: &mut Ui, p: &mut Panel) {
    ui.add(Slider::new(&mut p.inset, 0..=20).text("Отступ плавающей панели"));
    ui.add(Slider::new(&mut p.radius, 0..=48).text("Скругление панели"));
    ui.add(Slider::new(&mut p.opacity, 0..=100).text("Непрозрачность, %"));
    ui.add(Slider::new(&mut p.blur, 0..=40).text("Размытие обоев"));
    optional_color(ui, "Текст и значки", &mut p.text, [245; 3]);
    fonts(ui, &mut p.font, &mut p.size, false);
}
fn detail(ui: &mut Ui, a: &mut Item, name: bool) {
    if name {
        ui.label("Название");
        ui.add(
            TextEdit::singleline(&mut a.label)
                .char_limit(64)
                .hint_text("Стандартное"),
        );
    }
    fonts(ui, &mut a.font, &mut a.size, true);
    motion(ui, "При наведении", &mut a.motion);
}
fn list(ui: &mut Ui, rows: &mut Vec<Item>, options: &[(&str, &str)], buttons: bool) {
    let mut swap = None;
    for (i, a) in rows.iter_mut().enumerate() {
        let Some((_, title)) = options.iter().find(|x| x.0 == a.key) else {
            continue;
        };
        ui.push_id(&a.key.clone(), |ui| {
            ui.horizontal(|ui| {
                if ui.small_button("↑").clicked() && i > 0 {
                    swap = Some((i, i - 1));
                }
                if ui.small_button("↓").clicked() {
                    swap = Some((i, i + 1));
                }
                let mut show = !a.hidden;
                ui.checkbox(&mut show, *title);
                a.hidden = !show;
            });
            ui.indent("params", |ui| {
                ui.collapsing("Оформление", |ui| {
                    if !buttons && a.key != "logout" {
                        ui.label("Символ вместо иконки");
                        ui.add(
                            TextEdit::singleline(&mut a.glyph)
                                .char_limit(4)
                                .desired_width(80.),
                        );
                    }
                    if !buttons && a.key != "logout" || a.key == "title" {
                        detail(ui, a, !buttons);
                    } else {
                        motion(ui, "При наведении", &mut a.motion);
                    }
                });
            });
        });
    }
    if let Some((i, j)) = swap {
        if j < rows.len() {
            rows.swap(i, j);
        }
    }
    ui.horizontal_wrapped(|ui| {
        for &(key, title) in options {
            if !rows.iter().any(|a| a.key == key) && ui.small_button(format!("+ {title}")).clicked()
            {
                rows.push(Item {
                    key: key.into(),
                    ..Default::default()
                });
            }
        }
    });
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Target {
    Sidebar,
    Header,
    Player,
    Volume,
}
impl Target {
    pub fn title(self) -> &'static str {
        match self {
            Self::Sidebar => "Боковая панель",
            Self::Header => "Верхняя панель",
            Self::Player => "Плеер и кнопки",
            Self::Volume => "Громкость",
        }
    }
}
fn section(
    ui: &mut Ui,
    current: &mut Option<Target>,
    target: Target,
    glyph: &str,
    body: impl FnOnce(&mut Ui),
) {
    if current.is_some_and(|t| t != target) {
        return;
    }
    let open = current.is_some();
    let (r, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), if open { 42. } else { 54. }),
        Sense::click(),
    );
    ui.painter().rect_filled(
        r,
        12.,
        if response.hovered() || response.has_focus() {
            surface_hover()
        } else {
            surface()
        },
    );
    ui.painter().text(
        r.left_center() + vec2(26., 0.),
        Align2::CENTER_CENTER,
        if open { ARROW_LEFT } else { glyph },
        font(19., false),
        ink_dim(),
    );
    ui.painter().text(
        r.left_center() + vec2(52., 0.),
        Align2::LEFT_CENTER,
        target.title(),
        font(15., true),
        ink(),
    );
    ui.painter().text(
        r.right_center() - vec2(25., 0.),
        Align2::CENTER_CENTER,
        if open { glyph } else { CARET_RIGHT },
        font(17., false),
        ink_dim(),
    );
    if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        *current = (!open).then_some(target);
        ui.ctx().request_repaint();
    }
    if open && current.is_some() {
        ui.push_id(target, body);
    }
}
pub(super) fn reset_button(ui: &mut Ui, title: &str) -> bool {
    let id = ui.make_persistent_id(title);
    let pending = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or_default();
    if pending {
        let mut yes = false;
        ui.horizontal_wrapped(|ui| {
            label(ui, title.to_owned() + "?", 14., true, ink());
            yes = btn(
                ui,
                "Сбросить",
                100.,
                34.,
                Color32::LIGHT_RED,
                Color32::BLACK,
                14.,
            )
            .clicked();
            if yes || btn(ui, "Отмена", 84., 34., raised(), ink(), 14.).clicked() {
                ui.data_mut(|d| d.remove::<bool>(id));
            }
        });
        yes
    } else {
        if ui
            .add(Button::new(RichText::new(title).color(ink_dim())).frame(false))
            .clicked()
        {
            ui.data_mut(|d| d.insert_temp(id, true));
        }
        false
    }
}
pub(super) fn editor(
    ui: &mut Ui,
    current: &mut Option<Target>,
    l: &mut LayoutSpec,
    accent: [u8; 3],
    base: [u8; 3],
) {
    section(ui, current, Target::Sidebar, LAYOUT, |ui| {
        let s = &mut l.sidebar;
        panel_controls(ui, &mut s.panel);
        let mut fixed = s.width != 0;
        if ui.checkbox(&mut fixed, "Своя ширина").changed() {
            s.width = if fixed { 240 } else { 0 };
        }
        if fixed {
            ui.add(Slider::new(&mut s.width, 170..=380).text("Ширина"));
        }
        ui.add(Slider::new(&mut s.row, 30..=64).text("Высота строки"));
        ui.add(Slider::new(&mut s.icon, 12..=28).text("Размер иконок"));
        ui.add(Slider::new(&mut s.radius, 0..=32).text("Скругление кнопок"));
        ui.horizontal_wrapped(|ui| {
            for (k, v) in [
                (Mode::Full, "Полная"),
                (Mode::Icons, "Иконки"),
                (Mode::Hover, "Раскрывать при наведении"),
            ] {
                ui.selectable_value(&mut s.mode, k, v);
            }
        });
        if s.mode == Mode::Hover {
            motion(ui, "Раскрытие", &mut s.expand);
            motion(ui, "Сворачивание", &mut s.collapse);
        }
        ui.checkbox(&mut s.logo, "Логотип");
        if s.logo {
            ui.collapsing("Подпись и размер", |ui| {
                ui.add(Slider::new(&mut s.logo_size, 16..=44).text("Логотип"));
                detail(ui, &mut s.brand, true);
            });
        }
        ui.checkbox(&mut s.gear, "Шестерёнка");
        if s.gear {
            motion(ui, "Настройки", &mut s.settings);
        }
        list(ui, &mut s.items, NAV, false);
    });
    section(ui, current, Target::Header, MAGNIFYING_GLASS, |ui| {
        let h = &mut l.header;
        panel_controls(ui, &mut h.panel);
        optional_color(ui, "Фон панели", &mut h.color, base);
        ui.add(Slider::new(&mut h.position, 0..=100).text("Положение поиска, %"));
        ui.add(Slider::new(&mut h.width, 120..=900).text("Ширина поиска"));
        ui.add(Slider::new(&mut h.height, 28..=60).text("Высота поиска"));
        ui.add(Slider::new(&mut h.radius, 0..=32).text("Скругление поиска"));
        ui.add(TextEdit::singleline(&mut h.placeholder).char_limit(96));
        ui.collapsing("Шрифт и анимация поиска", |ui| {
            detail(ui, &mut h.search, false)
        });
        motion(ui, "При вводе", &mut h.typing);
        motion(ui, "Назад", &mut h.back);
        ui.checkbox(&mut h.login, "Показывать логин");
        ui.add(Slider::new(&mut h.profile_radius, 0..=32).text("Скругление профиля"));
        ui.collapsing("Оформление профиля", |ui| {
            detail(ui, &mut h.profile, false)
        });
        motion(ui, "Открытие меню", &mut h.open);
        motion(ui, "Закрытие меню", &mut h.close);
        ui.label("Меню профиля");
        list(ui, &mut h.items, &[ACCOUNT, NAV].concat(), false);
    });
    section(ui, current, Target::Player, PLAY_CIRCLE, |ui| {
        let p = &mut l.player;
        panel_controls(ui, &mut p.panel);
        ui.add(Slider::new(&mut p.cover_width, 28..=128).text("Ширина обложки"));
        ui.add(Slider::new(&mut p.cover, 28..=88).text("Высота обложки"));
        ui.checkbox(&mut p.top, "Прогресс над кнопками");
        motion(ui, "При наведении на шкалу", &mut p.timeline);
        motion(ui, "Смена трека", &mut p.track);
        motion(ui, "Лайк", &mut p.like);
        motion(ui, "Дизлайк", &mut p.dislike);
        list(ui, &mut p.items, BUTTONS, true);
    });
    {
        section(ui, current, Target::Volume, SPEAKER_HIGH, |ui| {
            let v = &mut l.player.volume;
            super::tabs::volume_mode(ui, v);
            if v.mode() == VolumeDisplay::Percent {
                return;
            }
            ui.horizontal_wrapped(|ui| {
                for (k, n) in [
                    (Shape::Line, "Линия"),
                    (Shape::Arc, "Дуга"),
                    (Shape::Wave, "Волна"),
                    (Shape::Spectrum, "Спектр"),
                ] {
                    ui.selectable_value(&mut v.shape, k, n);
                }
            });
            ui.checkbox(&mut v.round, "Скруглить шкалу");
            ui.add(Slider::new(&mut v.width, 48..=200).text("Ширина"));
            ui.add(Slider::new(&mut v.thickness, 1..=8).text("Толщина"));
            ui.add(Slider::new(&mut v.amplitude, 0..=7).text("Высота"));
            ui.add(Slider::new(&mut v.waves, 1..=12).text("Волны"));
            ui.add(Slider::new(&mut v.knob_size, 0..=24).text("Бегунок"));
            optional_color(ui, "Громкость", &mut v.progress, accent);
            optional_color(ui, "Остаток", &mut v.rail, [50; 3]);
        });
    }
    if current.is_some() {
        return;
    }
    ui.add_space(12.);
    if reset_button(ui, "Сбросить расположение и оформление панелей")
    {
        *l = LayoutSpec::default();
    }
}

//! Everything a theme can change beyond the everyday settings.
use super::{
    layout::*,
    widgets::{caption, optional_color, setting},
    *,
};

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
    setting(ui, "Отступ плавающей панели", &mut p.inset, 0..=20);
    setting(ui, "Скругление панели", &mut p.radius, 0..=48);
    setting(ui, "Непрозрачность, %", &mut p.opacity, 0..=100);
    setting(ui, "Размытие обоев", &mut p.blur, 0..=40);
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
#[derive(Clone, Copy, Hash)]
pub(super) enum Target {
    Sidebar,
    Header,
    Player,
    Volume,
}
pub(super) fn editor(
    ui: &mut Ui,
    target: Target,
    design: &mut Design,
    accent: [u8; 3],
    base: [u8; 3],
) {
    ui.spacing_mut().item_spacing.y = 8.;
    ui.spacing_mut().interact_size.y = 26.;
    let l = &mut design.layout;
    ui.push_id(target, |ui| match target {
        Target::Sidebar => {
            let s = &mut l.sidebar;
            panel_controls(ui, &mut s.panel);
            optional_color(ui, "Фон панели", &mut design.sidebar, base);
            setting(ui, "Высота строки", &mut s.row, 30..=64);
            setting(ui, "Размер иконок", &mut s.icon, 12..=28);
            setting(ui, "Скругление кнопок", &mut s.radius, 0..=32);
            if s.mode == Mode::Hover {
                motion(ui, "Раскрытие", &mut s.expand);
                motion(ui, "Сворачивание", &mut s.collapse);
            }
            caption(ui, "Логотип и пункты меню");
            ui.checkbox(&mut s.logo, "Показывать логотип");
            if s.logo {
                ui.collapsing("Подпись и размер", |ui| {
                    setting(ui, "Логотип", &mut s.logo_size, 16..=44);
                    detail(ui, &mut s.brand, true);
                });
            }
            ui.checkbox(&mut s.gear, "Кнопка настроек");
            if s.gear {
                motion(ui, "Кнопка настроек", &mut s.settings);
            }
            list(ui, &mut s.items, NAV, false);
        }
        Target::Header => {
            let h = &mut l.header;
            panel_controls(ui, &mut h.panel);
            optional_color(ui, "Фон панели", &mut h.color, base);
            caption(ui, "Поиск");
            setting(ui, "Положение поиска, %", &mut h.position, 0..=100);
            setting(ui, "Ширина поиска", &mut h.width, 120..=900);
            setting(ui, "Высота поиска", &mut h.height, 28..=60);
            setting(ui, "Скругление поиска", &mut h.radius, 0..=32);
            ui.add(TextEdit::singleline(&mut h.placeholder).char_limit(96));
            ui.collapsing("Шрифт и анимация поиска", |ui| {
                detail(ui, &mut h.search, false)
            });
            motion(ui, "Анимация при вводе", &mut h.typing);
            motion(ui, "Кнопка «Назад»", &mut h.back);
            caption(ui, "Профиль");
            ui.checkbox(&mut h.login, "Показывать логин");
            setting(ui, "Скругление профиля", &mut h.profile_radius, 0..=32);
            ui.collapsing("Оформление профиля", |ui| {
                detail(ui, &mut h.profile, false)
            });
            motion(ui, "Открытие меню", &mut h.open);
            motion(ui, "Закрытие меню", &mut h.close);
            ui.label("Меню профиля");
            list(ui, &mut h.items, &[ACCOUNT, NAV].concat(), false);
        }
        Target::Player => {
            let p = &mut l.player;
            panel_controls(ui, &mut p.panel);
            setting(ui, "Ширина обложки", &mut p.cover_width, 28..=128);
            setting(ui, "Высота обложки", &mut p.cover, 28..=88);
            setting(ui, "Ширина подписи трека", &mut p.title_width, 80..=220);
            setting(ui, "Расстояние между кнопками", &mut p.control_gap, 2..=12);
            ui.checkbox(&mut p.top, "Шкала над кнопками");
            setting(ui, "Ширина шкалы, %", &mut p.timeline_width, 20..=100);
            if p.timeline_width < 100 {
                setting(ui, "Сдвиг шкалы, %", &mut p.timeline_align, 0..=100);
            }
            ui.checkbox(&mut design.round, "Скруглить шкалу");
            setting(ui, "Толщина шкалы", &mut design.thickness, 1..=8);
            if design.shape != Shape::Line {
                setting(ui, "Высота изгиба", &mut design.amplitude, 0..=7);
            }
            if design.shape == Shape::Wave {
                setting(ui, "Число волн", &mut design.waves, 1..=12);
            }
            setting(ui, "Размер бегунка", &mut design.knob_size, 0..=24);
            ui.horizontal_wrapped(|ui| {
                optional_color(ui, "Пройденная часть", &mut design.progress, accent);
                optional_color(ui, "Остаток", &mut design.rail, [80; 3]);
                optional_color(ui, "Фон панели", &mut design.player, base);
            });
            motion(ui, "При наведении на шкалу", &mut p.timeline);
            motion(ui, "Смена трека", &mut p.track);
            motion(ui, "Лайк", &mut p.like);
            motion(ui, "Дизлайк", &mut p.dislike);
            caption(ui, "Порядок и анимация кнопок");
            list(ui, &mut p.items, BUTTONS, true);
        }
        Target::Volume => {
            let v = &mut l.player.volume;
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
            setting(ui, "Ширина", &mut v.width, 48..=200);
            setting(ui, "Толщина", &mut v.thickness, 1..=8);
            setting(ui, "Высота изгиба", &mut v.amplitude, 0..=7);
            setting(ui, "Число волн", &mut v.waves, 1..=12);
            setting(ui, "Бегунок", &mut v.knob_size, 0..=24);
            optional_color(ui, "Громкость", &mut v.progress, accent);
            optional_color(ui, "Остаток", &mut v.rail, [80; 3]);
        }
    });
}

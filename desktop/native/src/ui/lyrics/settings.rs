use super::*;
use crate::ui::settings::switch;
fn choices(ui: &mut Ui, title: &str, selected: &mut usize, items: &[&str]) {
    if ui.available_width() > 480. {
        ui.horizontal(|ui| {
            ui.set_height(46.);
            label(ui, title, 13., true, ink());
            ui.add_space((ui.available_width() - 314.).max(0.));
            ui.allocate_ui_with_layout(vec2(308., 29.), Layout::top_down(Align::Min), |ui| {
                choice_buttons(ui, selected, items)
            });
        });
    } else {
        label(ui, title, 11.5, false, ink_dim());
        choice_buttons(ui, selected, items);
    }
}
fn choice_buttons(ui: &mut Ui, selected: &mut usize, items: &[&str]) {
    let w = (ui.available_width() - 3. * (items.len() - 1) as f32) / items.len() as f32;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.;
        for (i, name) in items.iter().enumerate() {
            let (bg, fg) = if *selected == i {
                (Color32::from_gray(61), ink())
            } else {
                (Color32::from_gray(32), ink_dim())
            };
            if btn(ui, name, w, 29., bg, fg, 11.5).clicked() {
                *selected = i;
            }
        }
    });
    ui.add_space(5.);
}
fn range(ui: &mut Ui, title: &str, value: &mut f32, lo: f32, hi: f32, step: f64, suffix: &str) {
    let number = if step < 1. {
        format!("{value:.2}{suffix}")
    } else {
        format!("{value:.0}{suffix}")
    };
    let slider = |ui: &mut Ui| {
        ui.spacing_mut().slider_width = ui.available_width();
        ui.visuals_mut().widgets.inactive.bg_fill = Color32::from_gray(54);
        ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
        ui.visuals_mut().widgets.noninteractive.bg_fill = Color32::from_gray(54);
        ui.add(
            Slider::new(value, lo..=hi)
                .step_by(step)
                .show_value(false)
                .trailing_fill(true),
        );
    };
    if ui.available_width() > 480. {
        ui.horizontal(|ui| {
            ui.set_height(46.);
            label(ui, title, 13., true, ink());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.allocate_ui_with_layout(
                    vec2(240., 20.),
                    Layout::left_to_right(Align::Center),
                    slider,
                );
                label(ui, number, 12., false, ink_dim());
            });
        });
    } else {
        ui.horizontal(|ui| {
            label(ui, title, 12., false, ink_dim());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                label(ui, number, 12., true, ink())
            });
        });
        ui.scope(slider);
    }
}
pub(in crate::ui) fn options(ui: &mut Ui, p: &mut Prefs, a: Color32, track: Option<&str>) {
    ui.visuals_mut().selection.bg_fill = a;
    ui.horizontal(|ui| {
        label(ui, "Вид текста", 13., true, ink());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if btn(ui, "Сбросить", 78., 27., Color32::TRANSPARENT, ink_dim(), 11.).clicked() {
                p.text = Default::default();
                p.lyrics_size = 36.;
                p.lyrics_follow = true;
            }
        });
    });
    if let Some(id) = track {
        let before = p.lyric_delay(id);
        let mut delay = before;
        label(ui, "Тайминг этой песни", 12., false, ink_dim());
        ui.horizontal(|ui| {
            if pill(ui, "Раньше", false) {
                delay -= 100;
            }
            if btn(
                ui,
                &format!("{:+.1} с", delay as f32 / 1000.),
                70.,
                32.,
                surface_hover(),
                ink(),
                12.,
            )
            .on_hover_text("Обнулить")
            .clicked()
            {
                delay = 0;
            }
            if pill(ui, "Позже", false) {
                delay += 100;
            }
        });
        let delay = delay.clamp(-30_000, 30_000);
        if delay != before {
            p.set_lyric_delay(id, delay);
        }
    }
    let s = &mut p.text;
    ui.add_space(6.);
    ui.horizontal_wrapped(|ui| {
        label(ui, "Источник текста", 12., true, ink_dim());
        let items = ["Авто", "Яндекс Музыка", "LRCLIB", "NetEase", "Lyrics.ovh"];
        let r = btn(
            ui,
            "",
            ui.available_width().clamp(144., 212.),
            33.,
            surface_hover(),
            ink(),
            13.,
        );
        ui.painter().text(
            r.rect.left_center() + vec2(10., 0.),
            Align2::LEFT_CENTER,
            items[s.provider.min(4)],
            font(13., false),
            ink(),
        );
        let c = r.rect.right_center() - vec2(13., 0.);
        ui.painter()
            .line_segment([c + vec2(-4., -2.), c + vec2(0., 2.)], (1.5, ink_dim()));
        ui.painter()
            .line_segment([c + vec2(0., 2.), c + vec2(4., -2.)], (1.5, ink_dim()));
        let id = r.id.with("source");
        if r.clicked() {
            ui.memory_mut(|m| m.toggle_popup(id));
        }
        egui::popup::popup_below_widget(ui, id, &r, egui::PopupCloseBehavior::CloseOnClick, |ui| {
            for (i, name) in items.into_iter().enumerate() {
                let selected = s.provider == i;
                let row = btn(
                    ui,
                    "",
                    r.rect.width(),
                    32.,
                    if selected {
                        surface_hover()
                    } else {
                        Color32::TRANSPARENT
                    },
                    ink(),
                    13.,
                );
                ui.painter().text(
                    row.rect.left_center() + vec2(10., 0.),
                    Align2::LEFT_CENTER,
                    name,
                    font(13., false),
                    ink(),
                );
                if selected {
                    ui.painter().text(
                        row.rect.right_center() - vec2(10., 0.),
                        Align2::RIGHT_CENTER,
                        CHECK,
                        font(14., false),
                        a,
                    );
                }
                if row.clicked() {
                    s.provider = i;
                    ui.memory_mut(|m| m.close_popup());
                }
            }
        });
    });
    ui.add_space(10.);
    let wide = ui.available_width() > 480.;
    let card = if wide {
        egui::Frame::new()
            .fill(surface())
            .corner_radius(12.)
            .inner_margin(Margin::symmetric(20, 16))
    } else {
        egui::Frame::new()
    };
    card.show(ui, |ui| {
        label(ui, "ШРИФТ И СТРОКИ", 10.5, true, ink_dim());
        ui.add_space(5.);
        choices(
            ui,
            "Шрифт",
            &mut s.face,
            &["Гротеск", "Антиква", "Моно", "Свой"],
        );
        if s.face == 3 {
            if pill(ui, "Выбрать шрифт", false) {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Шрифт", &["ttf", "otf"])
                    .pick_file()
                {
                    if std::fs::read(&path)
                        .ok()
                        .and_then(|b| ab_glyph::FontArc::try_from_vec(b).ok())
                        .is_some()
                    {
                        s.custom = path.to_string_lossy().to_string();
                    }
                }
            }
            label(
                ui,
                std::path::Path::new(&s.custom)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy(),
                12.,
                false,
                ink_dim(),
            );
        }
        choices(
            ui,
            "Выравнивание",
            &mut s.align,
            &["Слева", "По центру", "Справа"],
        );
        choices(
            ui,
            "Активная строка",
            &mut s.highlight,
            &["Белая", "Акцент", "Караоке"],
        );
        if s.highlight == 2 {
            let mut mode = s.words as usize;
            choices(ui, "Подсветка", &mut mode, &["Вся строка", "По словам"]);
            s.words = mode == 1;
            choices(
                ui,
                "Анимация строки",
                &mut s.line_effect,
                &["Пружина", "Сдвиг", "Плавно"],
            );
            if s.words {
                choices(
                    ui,
                    "Анимация слов",
                    &mut s.word_effect,
                    &["Падение", "Волна"],
                );
            }
        }
        range(ui, "Размер строк", &mut p.lyrics_size, 18., 72., 1., " px");
        range(ui, "Между строками", &mut s.height, 1., 1.8, 0.02, "");
        range(ui, "Жирность", &mut s.weight, 400., 900., 50., "");
        range(
            ui,
            "Яркость остальных строк",
            &mut s.inactive,
            8.,
            70.,
            1.,
            "%",
        );
        range(ui, "Размытие строк", &mut s.line_blur, 0., 8., 0.5, " px");
    });
    ui.add_space(10.);
    card.show(ui, |ui| {
        label(ui, "ФОН И ЭФФЕКТЫ", 10.5, true, ink_dim());
        ui.add_space(5.);
        choices(
            ui,
            "Фон панели",
            &mut s.backdrop,
            &["Обложка", "Градиент", "Без фона"],
        );
        if s.backdrop == 0 {
            range(ui, "Размытие фона", &mut s.blur, 0., 90., 1., " px");
        }
        if s.backdrop != 2 {
            range(ui, "Яркость фона", &mut s.opacity, 0., 100., 1., "%");
        }
        for (title, value) in [
            ("Анимированные обложки", &mut s.animated),
            ("Большая обложка", &mut s.show_art),
            ("Свечение активной строки", &mut s.glow),
            ("Анимация строк", &mut s.motion),
            ("Автопрокрутка", &mut p.lyrics_follow),
            ("Визуализатор на весь экран", &mut s.viz),
            ("Участники записи", &mut s.credits),
            ("Подпись «Источник»", &mut s.origin),
        ] {
            ui.horizontal(|ui| {
                if wide {
                    ui.set_height(46.);
                }
                label(ui, title, 12.5, wide, ink());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    switch(ui, value, a)
                });
            });
            ui.add_space(4.);
        }
    });
    ui.add_space(10.);
    card.show(ui, |ui| {
        ui.horizontal(|ui| {
            label(ui, "Переводить текст", 13., true, ink());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                switch(ui, &mut s.translate, a)
            });
        });
        ui.label(
            RichText::new("При включении текст отправляется в Google Translate.")
                .size(11.5)
                .color(ink_dim()),
        );
        if s.translate {
            choices(
                ui,
                "Как показывать",
                &mut s.mode,
                &["Под строкой", "Вместо оригинала"],
            );
            choices(
                ui,
                "Язык перевода",
                &mut s.target,
                &["Русский", "English", "Українська"],
            );
        }
    });
}

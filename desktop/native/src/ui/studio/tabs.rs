use super::{
    actions::{Action, Slot},
    rail::RailStyle,
    *,
};
pub(super) fn optional_color(
    ui: &mut Ui,
    title: &str,
    color: &mut Option<[u8; 3]>,
    default: [u8; 3],
) {
    ui.horizontal(|ui| {
        let mut enabled = color.is_some();
        if ui.checkbox(&mut enabled, title).changed() {
            *color = enabled.then_some(default)
        }
        if let Some(value) = color {
            ui.color_edit_button_srgb(value);
        }
    });
}
pub(super) fn setting<T: egui::emath::Numeric>(
    ui: &mut Ui,
    name: &str,
    value: &mut T,
    range: std::ops::RangeInclusive<T>,
) -> bool {
    let width = ui.available_width();
    let control = |ui: &mut Ui| {
        let value_width = 50.;
        let slider_width = ui.available_width() - value_width - ui.spacing().item_spacing.x;
        let number = ui.add_sized(
            [value_width, 26.],
            DragValue::new(value).range(range.clone()),
        );
        ui.spacing_mut().slider_width = slider_width.max(1.);
        let slider = filled_slider(ui, Slider::new(value, range).show_value(false));
        number.changed() || slider.changed()
    };
    if width < 280. {
        label(ui, name, 14., false, ink());
        return ui.horizontal(control).inner;
    }
    ui.horizontal(|ui| {
        let title_width = (width * 0.42).min(250.);
        ui.add_sized(
            [title_width, 26.],
            Label::new(RichText::new(name).color(ink())).truncate(),
        )
        .on_hover_text(name);
        control(ui)
    })
    .inner
}

pub(super) fn timeline_controls(ui: &mut Ui, player: &mut layout::Player) {
    use layout::TimelineSpan;
    caption(ui, "Положение шкалы");
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(
            &mut player.timeline_span,
            TimelineSpan::Full,
            "На всю ширину",
        );
        ui.selectable_value(
            &mut player.timeline_span,
            TimelineSpan::Center,
            "В центре плеера",
        );
    });
    ui.checkbox(&mut player.top, "Шкала над кнопками");
    ui.checkbox(&mut player.timeline_times, "Показывать время");
    setting(ui, "Ширина шкалы, %", &mut player.timeline_width, 20..=100);
    ui.add_enabled_ui(player.timeline_width < 100, |ui| {
        setting(
            ui,
            "Положение по горизонтали, %",
            &mut player.timeline_align,
            0..=100,
        );
    });
}

fn controls(ui: &mut Ui, s: &mut Design, accent: [u8; 3], base: [u8; 3]) {
    caption(ui, "Шкала воспроизведения");

    let w = ui.available_width();
    ui.horizontal_wrapped(|ui| {
        for (shape, name) in [
            (Shape::Line, "Линия"),
            (Shape::Arc, "Дуга"),
            (Shape::Wave, "Волна"),
            (Shape::Spectrum, "Спектр"),
        ] {
            let selected = s.shape == shape;

            if btn(
                ui,
                name,
                (w / 4. - 8.).max(82.),
                34.,
                if selected { rgb(accent) } else { raised() },
                if selected {
                    accent_text(rgb(accent))
                } else {
                    ink()
                },
                14.,
            )
            .clicked()
            {
                s.shape = shape;
            }
        }
    });
    ui.checkbox(&mut s.round, "Скруглить шкалу прогресса");
    setting(ui, "Толщина", &mut s.thickness, 1..=8);
    if s.shape != Shape::Line {
        setting(ui, "Высота", &mut s.amplitude, 0..=7);
    }
    if s.shape == Shape::Wave {
        setting(ui, "Число волн", &mut s.waves, 1..=12);
    }
    setting(ui, "Размер бегунка", &mut s.knob_size, 0..=24);
    ui.checkbox(
        &mut s.show_play_icon,
        "Значок поверх картинки воспроизведения",
    );
    ui.checkbox(&mut s.spectrum_backdrop, "Спектр на фоне плеера");
    ui.horizontal_wrapped(|ui| {
        optional_color(ui, "Прогресс", &mut s.progress, accent);
        optional_color(ui, "Остаток", &mut s.rail, [50; 3]);
        optional_color(ui, "Плеер", &mut s.player, base);
        optional_color(ui, "Меню", &mut s.sidebar, base);
    });
    ui.add_space(12.);
    caption(ui, "Скругления");
    let c = &mut s.corners;
    for (name, value) in [
        ("Кнопки", &mut c.buttons),
        ("Карточки", &mut c.cards),
        ("Обложки", &mut c.covers),
        ("Поля ввода", &mut c.fields),
        ("Окна", &mut c.windows),
        ("Воспроизведение", &mut c.play),
        ("Строки треков", &mut c.rows),
    ] {
        setting(ui, name, value, 0..=40);
    }
}

pub(super) fn caption(ui: &mut Ui, title: &str) {
    label(ui, title, 15., true, ink());
}
pub(super) fn action_button(ui: &mut Ui, title: &str, width: f32) -> Response {
    btn(ui, title, width, 36., raised(), ink(), 14.)
}
fn field(ui: &mut Ui, title: &str, value: &mut String, limit: usize, placeholder: &str) -> bool {
    label(ui, title, 13., true, ink_dim());
    ui.add(
        TextEdit::singleline(value)
            .hint_text(placeholder)
            .desired_width(f32::INFINITY)
            .margin(Margin::symmetric(12, 11))
            .font(font(15., false))
            .char_limit(limit),
    )
    .changed()
}
fn palette(ui: &mut Ui, p: &mut Prefs) -> bool {
    let old = (p.custom_palette, p.accent);
    let c = &mut p.custom_palette;
    caption(ui, "Палитра");
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 6.;
        let w = ((ui.available_width() - 30.) / 6.).max(66.);
        for (name, color) in [
            ("Акцент", &mut p.accent),
            ("Фон", &mut c.background),
            ("Панели", &mut c.surface),
            ("Карточки", &mut c.raised),
            ("Наведение", &mut c.hover),
            ("Текст", &mut c.text),
        ] {
            ui.allocate_ui_with_layout(vec2(w, 104.), Layout::top_down(Align::Center), |ui| {
                ui.spacing_mut().interact_size = vec2(w, 54.);
                let response = ui.color_edit_button_srgb(color);
                ui.painter().rect_stroke(
                    response.rect,
                    corners().buttons,
                    Stroke::new(1_f32, blend(ink(), background(), 0.74)),
                    egui::StrokeKind::Inside,
                );
                label(ui, name, 13., true, ink());
                label(
                    ui,
                    format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2]),
                    12.,
                    false,
                    ink_dim(),
                );
            });
        }
    });
    old != (p.custom_palette, p.accent)
}
pub(super) fn volume_mode(ui: &mut Ui, v: &mut layout::Volume) {
    caption(ui, "Громкость в плеере");
    egui::Frame::new()
        .fill(surface())
        .inner_margin(4)
        .corner_radius(12)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.;
                let w = (ui.available_width() - 7.).max(310.);
                for (mode, title, f) in [
                    (VolumeDisplay::Slider, "Шкала", 0.26),
                    (VolumeDisplay::Both, "Шкала и проценты", 0.44),
                    (VolumeDisplay::Percent, "Проценты", 0.30),
                ] {
                    let active = mode == v.mode();
                    if btn(
                        ui,
                        title,
                        w * f,
                        36.,
                        if active { ink() } else { Color32::TRANSPARENT },
                        if active { background() } else { ink_dim() },
                        13.,
                    )
                    .clicked()
                    {
                        v.set_mode(mode)
                    }
                }
            });
        });
}
fn image_row(
    ui: &mut Ui,
    slot: Slot,
    key: &mut String,
    clip: &mut Option<media::Clip>,
    motion: bool,
    action: &mut Option<Action>,
) -> bool {
    let (title, glyph) = match slot {
        Slot::Logo => ("Изображение логотипа", WAVEFORM),
        Slot::Search => ("Значок поиска", MAGNIFYING_GLASS),
        Slot::Volume => ("Бегунок громкости", SPEAKER_HIGH),
        Slot::Wallpaper => ("Фон окна", LAYOUT),
        Slot::Play => ("Кнопка воспроизведения", PLAY_FILL),
        Slot::Knob => ("Бегунок", SLIDERS_HORIZONTAL),
    };
    let mut changed = false;
    ui.push_id(title, |ui| {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(42.), Sense::hover());
            ui.painter().rect_filled(r, 10., raised());
            if let Some(clip) = clip.as_mut() {
                Image::new((clip.texture(ui.ctx(), motion), r.size()))
                    .corner_radius(10)
                    .paint_at(ui, r);
            } else {
                ui.painter().text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    glyph,
                    font(19., false),
                    ink_dim(),
                );
            }
            ui.add_space(6.);
            label(ui, title, 14., true, ink());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !key.is_empty()
                    && action_button(ui, TRASH, 34.)
                        .on_hover_text("Убрать")
                        .clicked()
                {
                    key.clear();
                    *clip = None;
                    changed = true;
                }
                let button = if key.is_empty() {
                    "Выбрать"
                } else {
                    "Заменить"
                };
                if action_button(ui, button, 94.)
                    .on_hover_text("PNG, JPG, WebP или GIF до 8 МБ")
                    .clicked()
                {
                    *action = Some(Action::Choose(slot));
                }
            });
        });
        line(ui);
    });
    changed
}

pub(super) fn options(
    ui: &mut Ui,
    p: &mut Prefs,
    state: &mut Studio,
    action: &mut Option<Action>,
) -> bool {
    let mut changed = false;
    ui.spacing_mut().item_spacing.y = 9.;
    ui.spacing_mut().interact_size.y = 26.;
    ui.visuals_mut().selection.bg_fill = rgb(p.accent);
    ui.style_mut().override_font_id = Some(font(14., false));
    match state.tab {
        0 => {
            changed |= field(ui, "Название", &mut p.design_name, 64, "Моя тема");
            ui.add_space(3.);
            changed |= field(
                ui,
                "Описание",
                &mut p.design_description,
                240,
                "Добавить описание",
            );
            ui.add_space(14.);
            changed |= palette(ui, p);
            ui.add_space(12.);
            let volume = &mut p.local_style.design.layout.player.volume;
            let old = volume.mode();
            volume_mode(ui, volume);
            changed |= old != volume.mode();
        }
        1 => {
            let local = &mut p.local_style;
            label(ui, "PNG, JPG, WebP или GIF до 8 МБ", 13., false, ink_dim());
            ui.add_space(5.);
            for (slot, key, clip) in [
                (Slot::Volume, &mut local.volume, &mut state.clips.volume),
                (
                    Slot::Wallpaper,
                    &mut local.wallpaper,
                    &mut state.clips.background,
                ),
                (Slot::Play, &mut local.play, &mut state.clips.button),
                (Slot::Knob, &mut local.knob, &mut state.clips.marker),
            ] {
                changed |= image_row(ui, slot, key, clip, p.motion, action);
            }
            if !local.wallpaper.is_empty() {
                changed |= setting(ui, "Видимость фона, %", &mut local.design.wallpaper_opacity, 0..=100);
            }
        }
        2 => {
            let player = &mut p.local_style.design.layout.player;
            let before = (player.timeline_span, player.top, player.timeline_times,
                player.timeline_width, player.timeline_align);
            timeline_controls(ui, player);
            changed |= before != (player.timeline_span, player.top, player.timeline_times,
                player.timeline_width, player.timeline_align);
            ui.add_space(12.);
            let d = &p.local_style.design;
            let before = (
                RailStyle::from(d),
                d.corners,
                d.show_play_icon,
                d.spectrum_backdrop,
                d.player,
                d.sidebar,
            );
            controls(
                ui,
                &mut p.local_style.design,
                p.accent,
                p.custom_palette.background,
            );
            let d = &p.local_style.design;
            changed |= before
                != (
                    RailStyle::from(d),
                    d.corners,
                    d.show_play_icon,
                    d.spectrum_backdrop,
                    d.player,
                    d.sidebar,
                );
        }
        _ => {
            // Nested motion and ordering controls can change many different fields.
            let local = &mut p.local_style;
            let clips = &mut state.clips;
            let before = ui
                .input(|i| !i.events.is_empty() || i.pointer.any_down())
                .then(|| local.design.layout.clone());
            super::arrange::editor(
                ui,
                &mut state.panel,
                &mut local.design.layout,
                p.accent,
                p.custom_palette.background,
                |ui, target| {
                    use super::arrange::Target;
                    let (slot, key, clip) = match target {
                        Target::Sidebar => (Slot::Logo, &mut local.logo, &mut clips.logo),
                        Target::Header => (Slot::Search, &mut local.search, &mut clips.search),
                        _ => return,
                    };
                    changed |= image_row(ui, slot, key, clip, p.motion, action);
                },
            );
            changed |= before.is_some_and(|b| b != local.design.layout);
            if state.panel.is_some() {
                return changed;
            }
            ui.add_space(16.);
            if super::arrange::reset_button(ui, "Сбросить скругления, плеер и изображения")
            {
                changed = true;
                p.local_style = LocalStyle::default();
                state.clips = Clips::default();
            }
        }
    }
    changed
}

#[test]
fn settings_slider_keeps_label_and_controls_inside_the_column() {
    for width in [220., 410.] {
        let ctx = Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                ui.scope(|ui| {
                    ui.set_width(width);
                    let left = ui.min_rect().left();
                    let mut value = 40_u8;
                    setting(ui, "Максимальное скругление обложки", &mut value, 0..=40);
                    assert!(ui.min_rect().right() <= left + width + 1.);
                });
            });
        });
    }
}

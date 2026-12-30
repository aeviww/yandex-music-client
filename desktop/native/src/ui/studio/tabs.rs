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
fn setting(ui: &mut Ui, name: &str, v: &mut u8, range: std::ops::RangeInclusive<u8>) {
    ui.horizontal(|ui| {
        label(ui, name, 14., false, ink());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().slider_width = (ui.available_width() - 62.).clamp(110., 300.);
            ui.add(Slider::new(v, range).trailing_fill(true));
        });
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

fn caption(ui: &mut Ui, title: &str) {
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
pub(super) fn options(
    ui: &mut Ui,
    p: &mut Prefs,
    state: &mut Studio,
    action: &mut Option<Action>,
) -> bool {
    let mut changed = false;
    ui.spacing_mut().item_spacing.y = 9.;
    ui.spacing_mut().interact_size.y = 26.;
    ui.spacing_mut().slider_width = (ui.available_width() * 0.49).clamp(110., 300.);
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
            for (slot, title, key, clip) in [
                (
                    Slot::Logo,
                    "Логотип",
                    &mut local.logo,
                    &mut state.clips.logo,
                ),
                (
                    Slot::Search,
                    "Значок поиска",
                    &mut local.search,
                    &mut state.clips.search,
                ),
                (
                    Slot::Volume,
                    "Бегунок громкости",
                    &mut local.volume,
                    &mut state.clips.volume,
                ),
                (
                    Slot::Wallpaper,
                    "Фон окна",
                    &mut local.wallpaper,
                    &mut state.clips.background,
                ),
                (
                    Slot::Play,
                    "Кнопка воспроизведения",
                    &mut local.play,
                    &mut state.clips.button,
                ),
                (
                    Slot::Knob,
                    "Бегунок",
                    &mut local.knob,
                    &mut state.clips.marker,
                ),
            ] {
                ui.push_id(title, |ui| {
                    let row = ui
                        .horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(42.), Sense::hover());
                            ui.painter().rect_filled(r, 10., raised());
                            if let Some(c) = clip {
                                Image::new((c.texture(ui.ctx(), p.motion), r.size()))
                                    .corner_radius(10)
                                    .paint_at(ui, r);
                            } else {
                                let glyph = match slot {
                                    Slot::Logo => WAVEFORM,
                                    Slot::Search => MAGNIFYING_GLASS,
                                    Slot::Volume => SPEAKER_HIGH,
                                    Slot::Wallpaper => LAYOUT,
                                    Slot::Play => PLAY_FILL,
                                    Slot::Knob => SLIDERS_HORIZONTAL,
                                };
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
                                    changed = true;
                                    key.clear();
                                    *clip = None;
                                }
                                if action_button(
                                    ui,
                                    if key.is_empty() {
                                        "Выбрать"
                                    } else {
                                        "Заменить"
                                    },
                                    94.,
                                )
                                .clicked()
                                {
                                    *action = Some(Action::Choose(slot));
                                }
                            });
                        })
                        .response;
                    if row.contains_pointer() {
                        state.asset_focus = Some(slot);
                    }
                    if state.asset_focus == Some(slot) {
                        ui.painter().line_segment(
                            [row.rect.left_bottom(), row.rect.right_bottom()],
                            Stroke::new(1_f32, rgb(p.accent)),
                        );
                    }
                    line(ui);
                });
            }
            if !local.wallpaper.is_empty() {
                changed |= ui
                    .add(
                        Slider::new(&mut local.design.wallpaper_opacity, 0..=100)
                            .text("Видимость фона, %"),
                    )
                    .changed();
            }
        }
        2 => {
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
            let layout = &mut p.local_style.design.layout;
            let before = ui
                .input(|i| !i.events.is_empty() || i.pointer.any_down())
                .then(|| layout.clone());
            super::arrange::editor(
                ui,
                &mut state.panel,
                &mut p.local_style.design.layout,
                p.accent,
                p.custom_palette.background,
            );
            changed |= before.is_some_and(|b| b != p.local_style.design.layout);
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

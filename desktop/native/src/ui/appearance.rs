use super::settings::row;
use super::*;

const GAP: f32 = 8.;

fn columns(width: f32, minimum: f32, max: usize) -> usize {
    (((width + GAP) / (minimum + GAP)).floor() as usize).clamp(1, max)
}

fn column_width(width: f32, columns: usize) -> f32 {
    ((width - GAP * (columns - 1) as f32) / columns as f32).max(1.)
}

fn option_card(ui: &mut Ui, size: Vec2, selected: bool, accent: Color32) -> (Rect, Response) {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let fill = if selected {
        blend(raised(), accent, 0.1)
    } else if response.hovered() {
        surface_hover()
    } else {
        raised()
    };
    ui.painter().rect_filled(rect, studio::corners().cards, fill);
    if selected || response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            studio::corners().cards,
            Stroke::new(1_f32, blend(divider(), accent, 0.75)),
            StrokeKind::Inside,
        );
    }
    (rect, response.on_hover_cursor(CursorIcon::PointingHand))
}

fn subtitle(ui: &mut Ui, title: &str, description: &str) {
    label(ui, title, 14., true, ink());
    ui.add_space(2.);
    ui.add(
        Label::new(
            RichText::new(description)
                .font(font(12., false))
                .color(ink_dim()),
        )
        .wrap(),
    );
    ui.add_space(10.);
}

pub(super) fn appearance_cards(ui: &mut Ui, prefs: &mut Prefs, accent: Color32) -> bool {
    let starting = (
        prefs.app_font,
        prefs.app_font_file.clone(),
        prefs.theme.clone(),
        prefs.custom_palette,
    );
    subtitle(
        ui,
        "Шрифт приложения",
        "Меняет шрифт во всём интерфейсе: меню, списки, плеер и настройки.",
    );
    let width = ui.available_width();
    let font_columns = columns(width, 152., 3);
    let card_width = column_width(width, font_columns);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = GAP;
        for options in APP_FONTS.chunks(font_columns) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                for &(choice, title, key) in options {
                    let selected = prefs.app_font == choice;
                    let (rect, response) = option_card(ui, vec2(card_width, 65.), selected, accent);
                    let painter = ui
                        .painter()
                        .with_clip_rect(rect.shrink(8.).intersect(ui.clip_rect()));
                    painter.text(
                        rect.left_top() + vec2(12., 10.),
                        Align2::LEFT_TOP,
                        title,
                        font(12., false),
                        ink_dim(),
                    );
                    let sample = if card_width < 176. && matches!(key, "jetbrains" | "mono") {
                        "Моя волна"
                    } else {
                        "Моя волна · 01:23"
                    };
                    painter.text(
                        rect.left_top() + vec2(12., 33.),
                        Align2::LEFT_TOP,
                        sample,
                        preview_font(key, 16.),
                        ink(),
                    );
                    if selected {
                        painter.circle_filled(rect.right_center() - vec2(15., 0.), 2.3, accent);
                    }
                    response.widget_info(|| {
                        WidgetInfo::selected(WidgetType::Button, true, selected, title)
                    });
                    if response.clicked() {
                        prefs.app_font = choice;
                    }
                }
            });
        }
    });
    let (sample, _) = ui.allocate_exact_size(vec2(ui.available_width(), 37.), Sense::hover());
    ui.painter().rect_filled(sample, 8., raised());
    ui.painter()
        .with_clip_rect(sample.shrink(9.).intersect(ui.clip_rect()))
        .text(
            sample.left_center() + vec2(12., 0.),
            Align2::LEFT_CENTER,
            "Съешь ещё этих мягких французских булок, да выпей чаю · Aa Bb 0123",
            font(14., false),
            ink(),
        );
    if prefs.app_font == 8 {
        ui.add_space(5.);
        let name = std::path::Path::new(&prefs.app_font_file)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Выбери файл TTF или OTF.")
            .to_owned();
        let error = ui.id().with("font-import-error");
        row(ui, "Свой шрифт", &name, |ui| {
            if outline_button(ui, "Выбрать файл", 114.) {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Шрифты", &["ttf", "otf"])
                    .pick_file()
                {
                    if std::fs::read(&path)
                        .ok()
                        .and_then(|bytes| ab_glyph::FontArc::try_from_vec(bytes).ok())
                        .is_some()
                    {
                        prefs.app_font_file = path.to_string_lossy().into_owned();
                        ui.data_mut(|data| data.remove::<bool>(error));
                    } else {
                        ui.data_mut(|data| data.insert_temp(error, true));
                    }
                }
            }
        });
        if ui
            .data(|data| data.get_temp::<bool>(error))
            .unwrap_or(false)
        {
            ui.colored_label(Color32::LIGHT_RED, "Не удалось открыть файл шрифта");
        }
    }

    ui.add_space(26.);
    subtitle(ui, "Тема", "Цвета фона, панелей и текста.");
    let options = THEMES
        .into_iter()
        .chain([("custom", "Своя", prefs.custom_palette)])
        .collect::<Vec<_>>();
    if let Some(key) = theme_grid(ui, &options, &prefs.theme, accent) {
        prefs.theme = key.into();
    }
    if prefs.theme == "custom" {
        ui.add_space(8.);
        let palette = &mut prefs.custom_palette;
        ui.horizontal_wrapped(|ui| {
            for (title, color) in [
                ("Фон", &mut palette.background),
                ("Панели", &mut palette.surface),
                ("Карточки", &mut palette.raised),
                ("Наведение", &mut palette.hover),
                ("Текст", &mut palette.text),
            ] {
                ui.horizontal(|ui| {
                    label(ui, title, 12., false, ink_dim());
                    ui.color_edit_button_srgb(color);
                });
            }
        });
    }
    starting
        != (
            prefs.app_font,
            prefs.app_font_file.clone(),
            prefs.theme.clone(),
            prefs.custom_palette,
        )
}

pub(super) fn theme_grid<'a>(
    ui: &mut Ui,
    options: &[(&'a str, &str, ThemePalette)],
    current: &str,
    accent: Color32,
) -> Option<&'a str> {
    let mut clicked = None;
    let width = ui.available_width();
    let theme_columns = columns(width, 102., 6);
    let card_width = column_width(width, theme_columns);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = GAP;
        for themes in options.chunks(theme_columns) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                for &(key, title, palette) in themes {
                    let selected = current == key;
                    let (rect, response) = option_card(ui, vec2(card_width, 85.), selected, accent);
                    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
                    let swatch = Rect::from_min_size(
                        rect.left_top() + vec2(8., 8.),
                        vec2((card_width - 16.).max(1.), 44.),
                    );
                    painter.rect_filled(swatch, 7., rgb(palette.background));
                    let inside = swatch.shrink(6.);
                    let gap = 4.;
                    let first = (inside.width() - gap) * 0.34;
                    painter.rect_filled(
                        Rect::from_min_size(inside.left_bottom() - vec2(0., 18.), vec2(first, 18.)),
                        4.,
                        rgb(palette.surface),
                    );
                    painter.rect_filled(
                        Rect::from_min_max(
                            pos2(inside.left() + first + gap, inside.top()),
                            inside.right_bottom(),
                        ),
                        4.,
                        rgb(palette.raised),
                    );
                    painter.text(
                        rect.left_bottom() + vec2(8., -10.),
                        Align2::LEFT_BOTTOM,
                        title,
                        font(11.5, true),
                        ink(),
                    );
                    if selected {
                        painter.text(
                            rect.right_bottom() - vec2(8., 10.),
                            Align2::RIGHT_BOTTOM,
                            CHECK,
                            font(13., false),
                            accent,
                        );
                    }
                    response.widget_info(|| {
                        WidgetInfo::selected(WidgetType::Button, true, selected, title)
                    });
                    if response.clicked() {
                        clicked = Some(key);
                    }
                }
            });
        }
    });
    clicked
}

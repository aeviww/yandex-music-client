//! The appearance page: pick a theme first, adjust single things after.
use super::{
    actions::{Action, Slot},
    arrange::{self, Target},
    layout::{Mode, TimelineSpan, BUTTONS, NAV},
    library::OwnTheme,
    widgets::{image_row, setting},
    *,
};
use crate::ui::settings::{row, settings_card, switch};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) enum Tab {
    #[default]
    Themes,
    Catalog,
    Colors,
    Text,
    Panels,
    Player,
    Images,
}
const TABS: [(Tab, &str); 7] = [
    (Tab::Themes, "Темы"),
    (Tab::Catalog, "Каталог"),
    (Tab::Colors, "Цвета"),
    (Tab::Text, "Текст и размеры"),
    (Tab::Panels, "Панели"),
    (Tab::Player, "Плеер"),
    (Tab::Images, "Фон и значки"),
];
const ACCENTS: [[u8; 3]; 9] = [
    [245, 138, 174],
    [255, 77, 148],
    [255, 128, 108],
    [255, 190, 92],
    [124, 214, 148],
    [84, 209, 200],
    [109, 176, 255],
    [169, 155, 255],
    [214, 214, 222],
];
const GAP: f32 = 10.;

/// Collects changes while something is dragged and saves once afterwards.
#[derive(Default)]
pub(super) struct Edits(bool);
impl Edits {
    fn flush(&mut self, changed: bool, dragging: bool) -> bool {
        self.0 |= changed;
        !dragging && std::mem::take(&mut self.0)
    }
}

impl App {
    pub(in crate::ui) fn appearance_page(&mut self, ui: &mut Ui) {
        let before = Snapshot::take(&self.prefs);
        ui.horizontal_wrapped(|ui| {
            segments(ui, &mut self.studio.tab, &TABS);
        });
        ui.add_space(14.);
        if self.studio.busy || !self.studio.message.is_empty() {
            ui.horizontal(|ui| {
                if self.studio.busy {
                    ui.spinner();
                    note(ui, "Загружаем изображения…");
                } else {
                    if icon(ui, X, "Скрыть", ink_dim()) {
                        self.studio.message.clear();
                    } else {
                        note(ui, &self.studio.message);
                    }
                }
            });
            ui.add_space(8.);
        }
        let mut action = None;
        match self.studio.tab {
            Tab::Themes => self.themes_tab(ui, &mut action),
            Tab::Catalog => self.catalog_tab(ui),
            Tab::Colors => colors_tab(ui, &mut self.prefs),
            Tab::Text => text_tab(ui, &mut self.prefs),
            Tab::Panels => {
                self.preview_button(ui);
                mock(ui, &self.prefs, 190.);
                ui.add_space(14.);
                panels_tab(ui, &mut self.prefs);
            }
            Tab::Player => {
                let sample = self.theme_playback_sample();
                let spectrum = std::array::from_fn(|i| {
                    if self.prefs.motion && self.playing() {
                        f32::from_bits(
                            self.meter.spectrum[i].load(std::sync::atomic::Ordering::Relaxed),
                        )
                    } else {
                        // A still shape, so the spectrum style is visible without music.
                        0.12 + 0.3 * (i as f32 * 0.9).sin().abs()
                    }
                });
                self.preview_button(ui);
                super::sample::show(ui, &self.prefs, &mut self.studio, &spectrum, &sample);
                ui.add_space(14.);
                player_tab(ui, &mut self.prefs);
            }
            Tab::Images => images_tab(ui, &mut self.prefs, &mut self.studio, &mut action),
        }
        if let Some(action) = action {
            self.studio_file(action);
        }
        let changed = before != Snapshot::take(&self.prefs);
        if changed {
            ui.ctx().request_repaint();
        }
        let dragging = ui.input(|i| i.pointer.any_down());
        if self.studio.edits.flush(changed, dragging) {
            self.prefs.store_theme();
            if let Err(error) = self.try_save_prefs() {
                self.studio.message = format!("Не удалось сохранить: {error}");
            }
        }
        self.delete_theme_dialog(ui.ctx());
    }

    fn preview_button(&self, ui: &mut Ui) {
        let size = vec2(ui.available_width(), 32.);
        ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
            if pill(
                ui,
                &format!("{ARROWS_OUT_SIMPLE}  Посмотреть в приложении"),
                false,
            ) {
                super::preview::open(ui.ctx());
            }
        });
        ui.add_space(8.);
    }

    fn themes_tab(&mut self, ui: &mut Ui, action: &mut Option<Action>) {
        mock(ui, &self.prefs, 190.);
        ui.add_space(12.);
        self.own_theme_bar(ui, action);

        accents(ui, &mut self.prefs);

        section(ui, "Мои темы", |ui| {
            if pill(ui, "Импортировать", false) {
                *action = Some(Action::Import);
            }
            if pill(ui, &format!("{PLUS}  Создать"), false) {
                self.prefs.copy_theme();
                self.studio.tab = Tab::Colors;
            }
        });
        if self.prefs.my_themes.is_empty() {
            note(ui, "Здесь появятся темы, которые ты создашь, импортируешь из файла или установишь из каталога.");
        } else {
            let own: Vec<_> = self
                .prefs
                .my_themes
                .iter()
                .map(|t| (t.key(), t.name.clone(), t.palette, t.accent))
                .collect();
            let cards = own
                .iter()
                .map(|(k, n, p, a)| (k.as_str(), n.as_str(), *p, *a))
                .collect::<Vec<_>>();
            if let Some(key) = theme_grid(ui, &cards, &self.prefs.theme, false) {
                self.prefs.select_theme(key);
            }
        }
        for (title, light) in [("Тёмные", false), ("Светлые", true)] {
            section(ui, title, |_| {});
            if let Some(key) = theme_grid(ui, &builtin_cards(light), &self.prefs.theme, false) {
                self.prefs.select_theme(key);
            }
        }
    }

    /// Name and actions of the active own theme.
    fn own_theme_bar(&mut self, ui: &mut Ui, action: &mut Option<Action>) {
        let key = self.prefs.theme.clone();
        let Some(own) = self.prefs.own_theme_mut() else {
            return;
        };
        let (mut copy, mut publish) = (false, false);
        settings_card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.;
                let width = ((ui.available_width() - 8.) * 0.38).max(140.);
                field(ui, &mut own.name, "Название темы", width, false);
                field(
                    ui,
                    &mut own.description,
                    "Описание",
                    ui.available_width(),
                    false,
                );
            });
            limit(&mut own.name, 64);
            limit(&mut own.description, 120);
            ui.add_space(8.);
            ui.horizontal_wrapped(|ui| {
                publish = pill(ui, "Опубликовать на сайте", false);
                if pill(ui, "Сохранить в файл", false) {
                    *action = Some(Action::Export);
                }
                copy = pill(ui, "Дублировать", false);
                if pill(ui, "Удалить", false) {
                    self.studio.deleting = Some(key);
                }
            });
        });
        ui.add_space(12.);
        if copy {
            self.prefs.copy_theme();
        }
        if publish {
            self.prefs.store_theme();
            match crate::ui::theme_catalog::publish_url(&self.prefs) {
                Ok(url) => if let Err(error) = webbrowser::open(&url) {
                    self.studio.message = format!("Не удалось открыть браузер: {error}");
                },
                Err(error) => self.studio.message = error,
            }
        }
    }

    fn delete_theme_dialog(&mut self, ctx: &Context) {
        let Some(key) = self.studio.deleting.clone() else {
            return;
        };
        let Some(name) = self
            .prefs
            .my_themes
            .iter()
            .find(|t| t.key() == key)
            .map(|t| t.name.clone())
        else {
            self.studio.deleting = None;
            return;
        };
        let mut close = false;
        let modal = Modal::new(Id::new("delete-theme")).frame(dialog()).show(ctx, |ui| {
            ui.set_width(340.);
            label(ui, "Удалить тему?", 18., true, ink());
            ui.add_space(8.);
            note(ui, &format!("Тема «{name}» исчезнет из списка. Вернуть её можно только из сохранённого файла."));
            ui.add_space(18.);
            ui.horizontal(|ui| {
                if destructive(ui, "Удалить") {
                    self.prefs.delete_theme(&key);
                    self.save_prefs();
                    close = true;
                }
                close |= secondary(ui, "Отмена");
            });
        });
        if close || modal.should_close() {
            self.studio.deleting = None;
        }
    }
}

/// Everything this page may change, for a cheap "did anything change" check.
#[derive(PartialEq)]
struct Snapshot(
    String,
    [u8; 3],
    LocalStyle,
    Option<OwnTheme>,
    usize,
    (usize, String, u32, u32, u32, u32, [bool; 4]),
);
impl Snapshot {
    fn take(p: &Prefs) -> Self {
        Self(
            p.theme.clone(),
            p.accent,
            p.local_style.clone(),
            p.own_theme().cloned(),
            p.my_themes.len(),
            (
                p.app_font,
                p.app_font_file.clone(),
                p.scale.to_bits(),
                p.padding.to_bits(),
                p.width.to_bits(),
                p.player_height.to_bits(),
                [p.motion, p.show_search, p.show_playlists, p.show_covers],
            ),
        )
    }
}

fn limit(text: &mut String, chars: usize) {
    if let Some((end, _)) = text.char_indices().nth(chars) {
        text.truncate(end);
    }
}

fn section(ui: &mut Ui, title: &str, actions: impl FnOnce(&mut Ui)) {
    ui.add_space(22.);
    ui.horizontal(|ui| {
        ui.set_min_height(32.);
        label(ui, title, 16., true, ink());
        ui.with_layout(Layout::right_to_left(Align::Center), actions);
    });
    ui.add_space(8.);
}

pub(super) fn builtin_cards(
    light: bool,
) -> Vec<(&'static str, &'static str, ThemePalette, [u8; 3])> {
    THEMES
        .iter()
        .filter(|t| t.palette.is_light() == light)
        .map(|t| (t.key, t.title, t.palette, t.accent))
        .collect()
}

fn columns(width: f32, minimum: f32, max: usize) -> (usize, f32) {
    let n = (((width + GAP) / (minimum + GAP)).floor() as usize).clamp(1, max);
    (n, ((width - GAP * (n - 1) as f32) / n as f32).max(1.))
}

fn option_card(ui: &mut Ui, size: Vec2, selected: bool, title: &str) -> (Rect, Response) {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let radius = corners().cards;
    ui.painter().rect_filled(
        rect,
        radius,
        if response.hovered() {
            raised()
        } else {
            surface()
        },
    );
    if selected || response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            radius,
            Stroke::new(1.5_f32, accent()),
            StrokeKind::Inside,
        );
    }
    response.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, selected, title));
    (rect, response.on_hover_cursor(CursorIcon::PointingHand))
}

/// Cards that show a theme as a tiny window: sidebar, cover, text and play button.
pub(in crate::ui) fn theme_grid<'a>(
    ui: &mut Ui,
    options: &[(&'a str, &str, ThemePalette, [u8; 3])],
    current: &str,
    catalog: bool,
) -> Option<&'a str> {
    let mut clicked = None;
    let (n, width) = if catalog {
        columns(ui.available_width(), 212., 4)
    } else {
        columns(ui.available_width(), 128., 6)
    };
    let height = if catalog { (width - 14.) * 2. / 3. + 40. } else { 108. };
    ui.spacing_mut().item_spacing.y = GAP;
    for chunk in options.chunks(n) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for &(key, title, palette, tint) in chunk {
                let selected = current == key;
                let (rect, response) = option_card(ui, vec2(width, height), selected, title);
                if !ui.is_rect_visible(rect) {
                    continue;
                }
                let r = Rect::from_min_max(rect.min + vec2(7., 7.), rect.max - vec2(7., 33.));
                let paint = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
                let preview = catalog.then(|| theme_catalog::preview_texture(ui.ctx(), key)).flatten();
                if let Some(texture) = preview {
                    Image::new((texture, r.size())).corner_radius(8).paint_at(ui, r);
                } else {
                    swatch(&paint, r, palette, tint);
                }
                let mut text = egui::text::LayoutJob::simple_singleline(
                    title.to_owned(),
                    font(12.5, selected),
                    if selected { ink() } else { ink_dim() },
                );
                text.wrap.max_width = width - 22.;
                text.wrap.max_rows = 1;
                let text = paint.layout_job(text);
                let y = rect.bottom() - 17. - text.size().y / 2.;
                paint.galley(pos2(rect.left() + 11., y), text, ink());
                if response.on_hover_text(title).clicked() {
                    clicked = Some(key);
                }
            }
        });
    }
    clicked
}

fn swatch(paint: &Painter, r: Rect, p: ThemePalette, tint: [u8; 3]) {
    let text = rgb(p.text);
    paint.rect(
        r,
        8.,
        rgb(p.background),
        Stroke::new(1_f32, blend(rgb(p.background), text, 0.12)),
        StrokeKind::Inside,
    );
    let bar = |x: f32, y: f32, w: f32, h: f32, color: Color32| {
        paint.rect_filled(
            Rect::from_min_size(r.min + vec2(x, y), vec2(w, h)),
            h.min(5.) / 2.,
            color,
        );
    };
    for (i, w) in [18., 14., 16.].into_iter().enumerate() {
        let color = if i == 0 {
            rgb(tint)
        } else {
            blend(rgb(p.background), text, 0.34)
        };
        bar(8., 10. + i as f32 * 8., w, 3., color);
    }
    let left = 34.;
    let w = (r.width() - left - 8.).max(10.);
    paint.rect_filled(
        Rect::from_min_size(r.min + vec2(left, 8.), vec2(w, 27.)),
        5.,
        rgb(p.raised),
    );
    bar(left + 7., 15., w * 0.5, 4., text);
    bar(
        left + 7.,
        23.,
        w * 0.32,
        3.,
        blend(rgb(p.raised), text, 0.55),
    );
    let player = Rect::from_min_max(r.min + vec2(6., 43.), r.max - vec2(6., 6.));
    paint.rect_filled(player, 5., rgb(p.surface));
    paint.circle_filled(player.left_center() + vec2(11., 0.), 5., rgb(tint));
    let rail = Rect::from_min_max(
        player.left_center() + vec2(23., -1.5),
        player.right_center() + vec2(-9., 1.5),
    );
    paint.rect_filled(rail, 1.5, blend(rgb(p.surface), text, 0.2));
    paint.rect_filled(
        Rect::from_min_size(rail.min, vec2(rail.width() * 0.45, 3.)),
        1.5,
        rgb(tint),
    );
}

fn accents(ui: &mut Ui, p: &mut Prefs) {
    let own = theme::builtin(&p.theme).map(|t| t.accent);
    row(
        ui,
        "Акцент",
        "Кнопки, шкала трека и выбранные пункты.",
        |ui| {
            ui.spacing_mut().item_spacing.x = 6.;
            ui.spacing_mut().interact_size = vec2(30., 26.);
            ui.color_edit_button_srgb(&mut p.accent)
                .on_hover_text("Другой цвет");
            let first = own.filter(|c| !ACCENTS.contains(c));
            for c in ACCENTS.into_iter().rev().chain(first) {
                let selected = p.accent == c;
                let (r, response) = ui.allocate_exact_size(Vec2::splat(26.), Sense::click());
                let paint = ui.painter();
                if selected || response.hovered() || response.has_focus() {
                    paint.circle_stroke(
                        r.center(),
                        12.,
                        Stroke::new(1.5_f32, if selected { ink() } else { ink_muted() }),
                    );
                }
                paint.circle_filled(r.center(), 9., rgb(c));
                let tip = if Some(c) == own {
                    "Цвет темы"
                } else {
                    "Выбрать цвет"
                };
                response.widget_info(|| {
                    WidgetInfo::selected(WidgetType::RadioButton, true, selected, tip)
                });
                if response
                    .on_hover_text(tip)
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .clicked()
                {
                    p.accent = c;
                }
            }
        },
    );
}

fn color_row(ui: &mut Ui, title: &str, hint: &str, color: &mut [u8; 3]) {
    row(ui, title, hint, |ui| {
        let id = ui.id().with(("hex", title));
        let mut text = ui
            .data(|d| d.get_temp::<String>(id))
            .unwrap_or_else(|| format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2]));
        let response = field(ui, &mut text, "#RRGGBB", 96., false);
        if response.changed() {
            let hex = text.trim().trim_start_matches('#');
            if let Some(value) = hex::decode(hex)
                .ok()
                .and_then(|v| <[u8; 3]>::try_from(v).ok())
            {
                *color = value;
            }
        }
        if response.has_focus() {
            ui.data_mut(|d| d.insert_temp(id, text));
        } else {
            ui.data_mut(|d| d.remove::<String>(id));
        }
        ui.add_space(4.);
        ui.spacing_mut().interact_size = vec2(46., 28.);
        ui.color_edit_button_srgb(color);
    });
}

fn colors_tab(ui: &mut Ui, p: &mut Prefs) {
    mock(ui, p, 190.);
    ui.add_space(12.);
    if p.own_theme().is_none() {
        note(ui, &format!("«{}» — встроенная тема. Если изменить её цвета, рядом появится твоя копия, а сама тема останется прежней.", p.theme_title()));
        ui.add_space(10.);
    }
    color_row(
        ui,
        "Акцент",
        "Кнопки, шкала трека и выбранные пункты.",
        &mut p.accent,
    );
    let old = p.palette();
    let mut new = old;
    color_row(ui, "Фон", "Основной цвет окна.", &mut new.background);
    color_row(ui, "Текст", "Названия и подписи.", &mut new.text);
    let old_auto = p.own_theme().map_or(
        old == ThemePalette::derived(old.background, old.text),
        |t| t.auto_shades,
    );
    let mut auto = old_auto;
    let a = accent();
    row(
        ui,
        "Подбирать оттенки панелей",
        "Панели и карточки сами подстроятся под фон и текст.",
        |ui| switch(ui, &mut auto, a),
    );
    if !auto {
        color_row(
            ui,
            "Панели",
            "Плеер, меню и строки настроек.",
            &mut new.surface,
        );
        color_row(
            ui,
            "Карточки",
            "Кнопки и поля поверх панелей.",
            &mut new.raised,
        );
        color_row(ui, "Наведение", "Элемент под курсором.", &mut new.hover);
    }
    if auto && (auto != old_auto || new != old) {
        new = ThemePalette::derived(new.background, new.text);
    }
    if new != old || auto != old_auto {
        p.set_palette(new);
        if let Some(own) = p.own_theme_mut() {
            own.auto_shades = auto;
        }
    }
    if theme::contrast(rgb(new.background), rgb(new.text)) < 4.5 {
        ui.add_space(4.);
        error_text(
            ui,
            "Текст плохо виден на таком фоне. Сделай один из цветов светлее или темнее.",
        );
    }
}

fn text_tab(ui: &mut Ui, p: &mut Prefs) {
    label(ui, "Шрифт", 16., true, ink());
    ui.add_space(8.);
    let (n, width) = columns(ui.available_width(), 176., 4);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = GAP;
        for chunk in APP_FONTS.chunks(n) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                for &(choice, title, key) in chunk {
                    let selected = p.app_font == choice;
                    let (rect, response) = option_card(ui, vec2(width, 62.), selected, title);
                    let paint = ui
                        .painter()
                        .with_clip_rect(rect.shrink(8.).intersect(ui.clip_rect()));
                    paint.text(
                        rect.left_top() + vec2(13., 10.),
                        Align2::LEFT_TOP,
                        title,
                        font(11.5, false),
                        ink_dim(),
                    );
                    paint.text(
                        rect.left_top() + vec2(13., 30.),
                        Align2::LEFT_TOP,
                        "Моя волна",
                        preview_font(key, 16.),
                        ink(),
                    );
                    if response.clicked() {
                        p.app_font = choice;
                    }
                }
            });
        }
    });
    if p.app_font == 8 {
        ui.add_space(8.);
        custom_font(ui, p);
    }
    section(ui, "Размеры", |_| {});
    row(
        ui,
        "Масштаб интерфейса",
        "Также Ctrl + и Ctrl −.",
        |ui| {
            let mut scale = p.scale;
            let options = SCALES.map(|s| (s, format!("{:.0}%", s * 100.)));
            let options = options
                .iter()
                .map(|(s, t)| (*s, t.as_str()))
                .collect::<Vec<_>>();
            if segments(ui, &mut scale, &options) {
                p.scale = scale;
            }
        },
    );
    row(
        ui,
        "Отступы страницы",
        "Расстояние от края до содержимого.",
        |ui| amount(ui, &mut p.padding, 12.0..=56., ""),
    );
    let d = &mut p.local_style.design;
    let presets = [
        (
            "Прямые",
            Corners {
                buttons: 2,
                cards: 3,
                covers: 2,
                fields: 2,
                windows: 4,
                play: 3,
                rows: 2,
            },
        ),
        ("Мягкие", LocalStyle::standard().design.corners),
        (
            "Круглые",
            Corners {
                buttons: 17,
                cards: 20,
                covers: 14,
                fields: 18,
                windows: 24,
                play: 19,
                rows: 14,
            },
        ),
    ];
    row(
        ui,
        "Углы",
        "Кнопки, карточки, обложки и окна.",
        |ui| {
            let mut current = presets.iter().position(|(_, c)| *c == d.corners);
            let options = [0, 1, 2].map(|i| (Some(i), presets[i].0));
            if segments(ui, &mut current, &options) {
                d.corners = presets[current.unwrap_or(1)].1;
            }
        },
    );
    fine(ui, "Углы по отдельности", |ui| {
        let c = &mut d.corners;
        for (name, value) in [
            ("Кнопки", &mut c.buttons),
            ("Карточки", &mut c.cards),
            ("Обложки", &mut c.covers),
            ("Поля ввода", &mut c.fields),
            ("Окна", &mut c.windows),
            ("Кнопка воспроизведения", &mut c.play),
            ("Строки треков", &mut c.rows),
        ] {
            setting(ui, name, value, 0..=40);
        }
    });
    section(ui, "Движение", |_| {});
    let a = accent();
    row(
        ui,
        "Анимации",
        "Плавные переходы, движение волны и отклик на наведение.",
        |ui| switch(ui, &mut p.motion, a),
    );
}

fn custom_font(ui: &mut Ui, p: &mut Prefs) {
    let name = std::path::Path::new(&p.app_font_file)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Файл TTF или OTF с твоего компьютера.")
        .to_owned();
    let error = ui.id().with("font-import-error");
    row(ui, "Файл шрифта", &name, |ui| {
        if !pill(ui, "Выбрать файл", false) {
            return;
        }
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Шрифты", &["ttf", "otf"])
            .pick_file()
        else {
            return;
        };
        let valid = std::fs::read(&path)
            .ok()
            .and_then(|bytes| ab_glyph::FontArc::try_from_vec(bytes).ok())
            .is_some();
        if valid {
            p.app_font_file = path.to_string_lossy().into_owned();
        }
        ui.data_mut(|data| data.insert_temp(error, !valid));
    });
    if ui
        .data(|data| data.get_temp::<bool>(error))
        .unwrap_or(false)
    {
        error_text(
            ui,
            "Не удалось открыть этот файл шрифта. Попробуй другой TTF или OTF.",
        );
    }
}

fn amount<T: egui::emath::Numeric>(
    ui: &mut Ui,
    value: &mut T,
    range: std::ops::RangeInclusive<T>,
    suffix: &str,
) {
    filled_slider(ui, Slider::new(value, range).integer().suffix(suffix));
}

fn fine(ui: &mut Ui, title: &str, content: impl FnOnce(&mut Ui)) {
    ui.add_space(2.);
    egui::CollapsingHeader::new(RichText::new(title).font(font(13., false)).color(ink_dim())).show(
        ui,
        |ui| {
            ui.add_space(4.);
            settings_card(ui, content);
        },
    );
    ui.add_space(6.);
}

/// Switches a panel between lying flat and floating above the background.
fn floating(ui: &mut Ui, panel: &mut layout::Panel) {
    let old = panel.inset > 0;
    let mut on = old;
    let a = accent();
    row(
        ui,
        "Плавающая панель",
        "Отступ от краёв окна и скруглённые углы.",
        |ui| switch(ui, &mut on, a),
    );
    if on != old {
        (panel.inset, panel.radius) = if on { (8, 16) } else { (0, 0) };
    }
}

fn visible_items(ui: &mut Ui, title: &str, items: &mut Vec<layout::Item>, names: &[(&str, &str)]) {
    settings_card(ui, |ui| {
        label(ui, title, 13., true, ink());
        ui.add_space(6.);
        ui.horizontal_wrapped(|ui| {
            for (key, title) in names {
                let shown = items.iter().any(|item| item.key == *key && !item.hidden);
                let text = if shown {
                    format!("{CHECK}  {title}")
                } else {
                    (*title).to_owned()
                };
                if pill(ui, &text, shown) {
                    match items.iter_mut().find(|item| item.key == *key) {
                        Some(item) => item.hidden = shown,
                        None => items.push(layout::Item {
                            key: (*key).into(),
                            ..Default::default()
                        }),
                    }
                }
            }
        });
    });
    ui.add_space(5.);
}

fn panels_tab(ui: &mut Ui, p: &mut Prefs) {
    let a = accent();
    let (tint, base) = (p.accent, p.palette().surface);
    label(ui, "Боковая панель", 16., true, ink());
    ui.add_space(8.);
    let s = &mut p.local_style.design.layout.sidebar;
    row(ui, "Вид", "", |ui| {
        segments(
            ui,
            &mut s.mode,
            &[
                (Mode::Full, "Полная"),
                (Mode::Icons, "Значки"),
                (Mode::Hover, "Раскрывать при наведении"),
            ],
        );
    });
    if s.mode != Mode::Icons {
        row(ui, "Ширина", "", |ui| {
            if s.width == 0 {
                amount(ui, &mut p.width, 192.0..=320., "");
            } else {
                amount(ui, &mut s.width, 170..=380, "");
            }
        });
    }
    floating(ui, &mut s.panel);
    visible_items(ui, "Что показывать в меню", &mut s.items, NAV);
    row(ui, "Плейлисты в меню", "", |ui| {
        switch(ui, &mut p.show_playlists, a)
    });
    if p.show_playlists {
        row(ui, "Обложки плейлистов", "", |ui| {
            switch(ui, &mut p.show_covers, a)
        });
    }

    section(ui, "Верхняя панель", |_| {});
    row(ui, "Строка поиска", "", |ui| {
        switch(ui, &mut p.show_search, a)
    });
    let h = &mut p.local_style.design.layout.header;
    if p.show_search {
        row(ui, "Положение поиска", "", |ui| {
            segments(
                ui,
                &mut h.position,
                &[(0, "Слева"), (50, "По центру"), (100, "Справа")],
            );
        });
    }
    row(
        ui,
        "Имя в кнопке профиля",
        "Без него останется только значок.",
        |ui| switch(ui, &mut h.login, a),
    );
    floating(ui, &mut h.panel);

    section(ui, "Тонкая настройка", |_| {});
    fine(ui, "Боковая панель подробнее", |ui| {
        arrange::editor(ui, Target::Sidebar, &mut p.local_style.design, tint, base)
    });
    fine(ui, "Верхняя панель подробнее", |ui| {
        arrange::editor(ui, Target::Header, &mut p.local_style.design, tint, base)
    });
    reset_layout(
        ui,
        p,
        "Вернуть стандартные панели",
        |new, old| {
            old.layout.sidebar = new.layout.sidebar;
            old.layout.header = new.layout.header;
            old.sidebar = None;
        },
    );
}

const SHAPES: [(Shape, &str); 4] = [
    (Shape::Line, "Линия"),
    (Shape::Arc, "Дуга"),
    (Shape::Wave, "Волна"),
    (Shape::Spectrum, "Спектр"),
];

fn player_tab(ui: &mut Ui, p: &mut Prefs) {
    let a = accent();
    let (tint, base) = (p.accent, p.palette().surface);
    let d = &mut p.local_style.design;
    row(
        ui,
        "Форма шкалы",
        "Спектр движется под музыку.",
        |ui| {
            segments(ui, &mut d.shape, &SHAPES);
        },
    );
    let player = &mut d.layout.player;
    row(ui, "Положение шкалы", "", |ui| {
        segments(
            ui,
            &mut player.timeline_span,
            &[
                (TimelineSpan::Center, "Под кнопками"),
                (TimelineSpan::Full, "На всю ширину"),
            ],
        );
    });
    row(ui, "Время трека", "", |ui| {
        switch(ui, &mut player.timeline_times, a)
    });
    row(ui, "Громкость", "", |ui| {
        let mut mode = player.volume.mode();
        if segments(
            ui,
            &mut mode,
            &[
                (VolumeDisplay::Slider, "Шкала"),
                (VolumeDisplay::Percent, "Проценты"),
                (VolumeDisplay::Both, "Шкала и проценты"),
            ],
        ) {
            player.volume.set_mode(mode);
        }
    });
    if player.volume.mode() == VolumeDisplay::Both {
        row(ui, "Процент рядом со шкалой", "Показывать процент серым текстом.", |ui| {
            switch(ui, &mut player.volume.read_only_percent, a)
        });
    }
    floating(ui, &mut player.panel);
    row(ui, "Высота", "60 px — компактный плеер. Отступы снаружи задаются отдельно.", |ui| {
        let mut height = player.height.unwrap_or_else(|| {
            (p.player_height as u8).max(player.cover + 36).clamp(60, 140)
        });
        let previous = height;
        amount(ui, &mut height, 60..=140, " px");
        if height != previous {
            player.height = Some(height);
        }
    });
    row(
        ui,
        "Спектр на фоне",
        "Полосы за кнопками, пока играет музыка.",
        |ui| switch(ui, &mut d.spectrum_backdrop, a),
    );
    visible_items(
        ui,
        "Что показывать в плеере",
        &mut d.layout.player.items,
        BUTTONS,
    );

    section(ui, "Тонкая настройка", |_| {});
    fine(ui, "Плеер подробнее", |ui| {
        arrange::editor(ui, Target::Player, d, tint, base)
    });
    fine(ui, "Шкала громкости", |ui| {
        arrange::editor(ui, Target::Volume, d, tint, base)
    });
    reset_layout(
        ui,
        p,
        "Вернуть стандартный плеер",
        |new, old| {
            let corners = old.corners;
            let (sidebar, header) = (old.layout.sidebar.clone(), old.layout.header.clone());
            let (panel, wallpaper) = (old.sidebar, old.wallpaper_opacity);
            *old = new;
            (old.corners, old.sidebar, old.wallpaper_opacity) = (corners, panel, wallpaper);
            (old.layout.sidebar, old.layout.header) = (sidebar, header);
        },
    );
}

fn reset_layout(ui: &mut Ui, p: &mut Prefs, title: &str, apply: impl FnOnce(Design, &mut Design)) {
    let standard = LocalStyle::standard().design;
    let mut next = p.local_style.design.clone();
    apply(standard, &mut next);
    ui.add_space(10.);
    ui.add_enabled_ui(next != p.local_style.design, |ui| {
        if secondary(ui, title) {
            p.local_style.design = next;
        }
    });
}

fn images_tab(ui: &mut Ui, p: &mut Prefs, state: &mut Studio, action: &mut Option<Action>) {
    use effects::Scene;
    let a = accent();
    let fx = &mut p.local_style.design.effects;
    section(ui, "Эффекты", |_| {});
    ui.horizontal_wrapped(|ui| {
        for (scene, title) in [(Scene::None, "Нет"), (Scene::Snow, "Снег"), (Scene::Orbit, "Космокот"),
            (Scene::Petals, "Лепестки"), (Scene::Fireflies, "Светлячки"), (Scene::Rain, "Дождь")] {
            if pill(ui, title, fx.scene == scene) { fx.scene = scene; }
        }
    });
    if fx.scene != Scene::None {
        ui.add_space(10.);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 132.), Sense::hover());
        ui.painter().rect_filled(r, 12., surface());
        if let Some(clip) = &mut state.clips.background {
            clip.background(ui, r, p.local_style.design.wallpaper_opacity, p.motion);
        }
        let live = fx.active(p.motion);
        live.paint(ui, r, false);
        live.hero(ui, r);
        let rail = r.shrink(24.);
        let at = pos2(rail.center().x, rail.bottom());
        ui.painter().line_segment([pos2(rail.left(),at.y),pos2(rail.right(),at.y)], Stroke::new(3.0_f32,track()));
        ui.painter().line_segment([pos2(rail.left(),at.y),at], Stroke::new(3.0_f32,a));
        live.marker(ui,rail,at,22.,a);
        row(ui, "Анимация", if p.motion { "" } else { "Отключена в общих настройках" },
            |ui| switch(ui, &mut fx.animate, a));
        if fx.animate {
            row(ui, "Скорость", "", |ui| amount(ui, &mut fx.speed, 10..=200, "%"));
        }
        row(ui, "Плотность", "", |ui| amount(ui, &mut fx.density, 0..=100, "%"));
        row(ui, "Видимость частиц", "", |ui| amount(ui, &mut fx.opacity, 0..=100, "%"));
        row(ui, "Эффекты на панелях", "Меню, поиск и плеер", |ui| switch(ui, &mut fx.panels, a));
        row(ui, "Фигурный бегунок", "Своя картинка бегунка имеет приоритет", |ui| switch(ui, &mut fx.marker, a));
        row(ui, "Украшения в «Моей волне»", "Гирлянда или космокот поверх волны", |ui| switch(ui, &mut fx.hero, a));
    }
    section(ui, "Картинки", |_| {});
    note(ui, "PNG, JPG, WebP или GIF до 8 МБ. При экспорте картинки сохраняются внутри файла темы.");
    ui.add_space(10.);
    let busy = state.busy;
    ui.add_enabled_ui(!busy, |ui| {
        settings_card(ui, |ui| {
            let s = &mut p.local_style;
            let c = &mut state.clips;
            for (slot, key, clip) in [
                (Slot::Wallpaper, &mut s.wallpaper, &mut c.background),
                (Slot::Logo, &mut s.logo, &mut c.logo),
                (Slot::Play, &mut s.play, &mut c.button),
                (Slot::Knob, &mut s.knob, &mut c.marker),
                (Slot::Volume, &mut s.volume, &mut c.volume),
                (Slot::Search, &mut s.search, &mut c.search),
            ] {
                if image_row(ui, slot, key, clip, p.motion, action) {
                    state.images[slot.index()].clear();
                }
            }
        });
        ui.add_space(8.);
        if !p.local_style.wallpaper.is_empty() {
            row(ui, "Видимость фона", "", |ui| {
                amount(
                    ui,
                    &mut p.local_style.design.wallpaper_opacity,
                    0..=100,
                    "%",
                )
            });
        }
        if !p.local_style.play.is_empty() {
            let a = accent();
            row(
                ui,
                "Значок поверх кнопки",
                "Треугольник и пауза поверх своей картинки.",
                |ui| switch(ui, &mut p.local_style.design.show_play_icon, a),
            );
        }
    });
}

/// Stand-ins for album art, so the theme is judged next to foreign colours.
const COVERS: [[u8; 3]; 6] = [
    [176, 96, 82],
    [70, 98, 142],
    [198, 164, 104],
    [92, 132, 112],
    [126, 92, 142],
    [150, 160, 170],
];

/// A drawing of the main window that follows the current colours and layout.
fn mock(ui: &mut Ui, p: &Prefs, height: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    if !ui.is_rect_visible(r) {
        return;
    }
    let d = p.design();
    let paint = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    let radius = |n: u8| f32::from(n) * 0.7;
    let whole = r;
    paint.rect_filled(whole, radius(d.corners.windows), background());
    let r = r.shrink(1.);
    let bar = |at: Pos2, w: f32, h: f32, c: Color32| {
        paint.rect_filled(Rect::from_min_size(at, vec2(w, h)), h / 2., c);
    };
    let faint = blend(background(), ink(), 0.3);
    let panel = |r: Rect, panel: &layout::Panel, color: Option<[u8; 3]>| {
        let r = r.shrink(f32::from(panel.inset) * 0.6);
        let fill = color.map(rgb).unwrap_or(if panel.inset > 0 {
            surface()
        } else {
            background()
        });
        paint.rect_filled(r, radius(panel.radius), fill);
        r
    };

    let foot = Rect::from_min_max(pos2(r.left(), r.bottom() - 46.), r.max);
    let s = &d.layout.sidebar;
    let wide = s.mode == Mode::Full;
    let side_width = if wide {
        (if s.width == 0 {
            p.width
        } else {
            s.width.into()
        }) * 0.62
    } else {
        44.
    };
    let side = panel(
        Rect::from_min_max(r.min, pos2(r.left() + side_width, foot.top())),
        &s.panel,
        d.sidebar,
    );
    let mut y = side.top() + 15.;
    if s.logo {
        paint.text(
            pos2(side.left() + 14., y),
            Align2::LEFT_CENTER,
            if wide { "mashiro" } else { "m" },
            font(12., true),
            ink(),
        );
    }
    y += 20.;
    for (i, item) in s.items.iter().filter(|item| !item.hidden).enumerate() {
        if y > side.bottom() - 8. {
            break;
        }
        let Some((_, glyph, title)) = crate::ui::shell::route_info(item) else {
            continue;
        };
        let line = Rect::from_min_max(
            pos2(side.left() + 7., y - 8.),
            pos2(side.right() - 7., y + 8.),
        );
        if i == 0 {
            paint.rect_filled(line, radius(s.radius), accent().gamma_multiply(0.16));
        }
        let c = if i == 0 { accent() } else { ink_dim() };
        paint.text(
            line.left_center() + vec2(12., 0.),
            Align2::CENTER_CENTER,
            glyph,
            font(10., false),
            c,
        );
        if wide {
            paint
                .with_clip_rect(line.intersect(paint.clip_rect()))
                .text(
                    line.left_center() + vec2(24., 0.),
                    Align2::LEFT_CENTER,
                    title,
                    font(9.5, false),
                    if i == 0 { ink() } else { ink_dim() },
                );
        }
        y += 18.;
    }

    let h = &d.layout.header;
    let head = panel(
        Rect::from_min_max(
            pos2(r.left() + side_width, r.top()),
            pos2(r.right(), r.top() + 32.),
        ),
        &h.panel,
        h.color,
    )
    .shrink2(vec2(10., 0.));
    let profile = if h.login { 46. } else { 18. };
    paint.rect_filled(
        Rect::from_center_size(
            head.right_center() - vec2(profile / 2., 0.),
            vec2(profile, 16.),
        ),
        radius(h.profile_radius),
        raised(),
    );
    if p.show_search {
        let space = head.width() - profile - 12.;
        let w = (f32::from(h.width) * 0.5).min(space);
        let x = head.left() + (space - w) * f32::from(h.position) / 100.;
        let q = Rect::from_center_size(pos2(x + w / 2., head.center().y), vec2(w, 17.));
        paint.rect_filled(q, radius(h.radius), raised());
        paint.text(
            q.left_center() + vec2(10., 0.),
            Align2::CENTER_CENTER,
            MAGNIFYING_GLASS,
            font(9., false),
            ink_dim(),
        );
        bar(q.left_center() + vec2(20., -1.5), w * 0.35, 3., faint);
    }

    let body = Rect::from_min_max(
        pos2(r.left() + side_width + 14., r.top() + 40.),
        pos2(r.right() - 14., foot.top() - 6.),
    );
    paint.text(
        body.min,
        Align2::LEFT_TOP,
        "Главное",
        font(14., true),
        ink(),
    );
    let size = (body.height() - 44.).clamp(20., 90.);
    let mut x = body.left();
    let mut i = 0;
    while x + size <= body.right() {
        let art = Rect::from_min_size(pos2(x, body.top() + 23.), Vec2::splat(size));
        paint.rect_filled(art, radius(d.corners.covers), rgb(COVERS[i % COVERS.len()]));
        bar(
            art.left_bottom() + vec2(0., 7.),
            size * 0.7,
            4.,
            blend(background(), ink(), 0.75),
        );
        bar(art.left_bottom() + vec2(0., 15.), size * 0.45, 3., faint);
        x += size + 12.;
        i += 1;
    }

    let player = &d.layout.player;
    let foot = panel(foot, &player.panel, d.player);
    let play = foot.center() - vec2(0., 5.);
    paint.rect_filled(
        Rect::from_center_size(play, Vec2::splat(18.)),
        radius(d.corners.play).min(9.),
        accent(),
    );
    paint.text(
        play,
        Align2::CENTER_CENTER,
        PLAY_FILL,
        font(8., false),
        accent_text(accent()),
    );
    for (dx, glyph) in [(-22., SKIP_BACK_FILL), (22., SKIP_FORWARD_FILL)] {
        paint.text(
            play + vec2(dx, 0.),
            Align2::CENTER_CENTER,
            glyph,
            font(9., false),
            ink_dim(),
        );
    }
    let art = Rect::from_center_size(foot.left_center() + vec2(22., 0.), Vec2::splat(24.));
    paint.rect_filled(art, radius(d.corners.covers).min(8.), rgb(COVERS[0]));
    bar(art.right_top() + vec2(8., 6.), 52., 4., ink());
    bar(art.right_top() + vec2(8., 14.), 34., 3., faint);
    let w = if player.timeline_span == TimelineSpan::Center {
        foot.width() * 0.34
    } else {
        foot.width() - 24.
    };
    let rail = pos2(foot.center().x - w / 2., foot.bottom() - 7.);
    bar(rail, w, 2.5, track());
    bar(rail, w * 0.4, 2.5, d.progress.map(rgb).unwrap_or(accent()));
    let volume = player.volume.mode();
    let right = foot.right_center() - vec2(12., 5.);
    let mut end = right.x;
    if volume != VolumeDisplay::Slider {
        paint.text(
            right,
            Align2::RIGHT_CENTER,
            "65%",
            font(9., false),
            ink_dim(),
        );
        end -= 28.;
    }
    if volume != VolumeDisplay::Percent {
        bar(pos2(end - 46., right.y - 1.5), 46., 3., track());
        bar(pos2(end - 46., right.y - 1.5), 30., 3., accent());
    }
    let border = Stroke::new(1_f32, divider());
    paint.rect_stroke(whole, radius(d.corners.windows), border, StrokeKind::Inside);
}

#[test]
fn drag_writes_once_even_when_release_has_no_change() {
    let mut edits = Edits::default();
    for _ in 0..60 {
        assert!(!edits.flush(true, true));
    }
    assert!(edits.flush(false, false));
    assert!(!edits.flush(false, false));
    assert!(edits.flush(true, false));
}

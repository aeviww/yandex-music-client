//! Small controls shared by the appearance page and its fine tuning.
use super::{
    actions::{Action, Slot},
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

pub(super) fn caption(ui: &mut Ui, title: &str) {
    label(ui, title, 14., true, ink());
}
pub(super) fn action_button(ui: &mut Ui, title: &str, width: f32) -> Response {
    btn(ui, title, width, 36., raised(), ink(), 14.)
}
pub(super) fn image_row(
    ui: &mut Ui,
    slot: Slot,
    key: &mut String,
    clip: &mut Option<media::Clip>,
    motion: bool,
    action: &mut Option<Action>,
) -> bool {
    let (title, glyph) = match slot {
        Slot::Logo => ("Логотип", WAVEFORM),
        Slot::Search => ("Значок поиска", MAGNIFYING_GLASS),
        Slot::Volume => ("Бегунок громкости", SPEAKER_HIGH),
        Slot::Wallpaper => ("Фон окна", LAYOUT),
        Slot::Play => ("Кнопка воспроизведения", PLAY_FILL),
        Slot::Knob => ("Бегунок шкалы трека", SLIDERS_HORIZONTAL),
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

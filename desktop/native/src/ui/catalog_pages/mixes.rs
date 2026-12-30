use super::*;

impl App {
    pub(crate) fn request_mixes(&mut self) {
        self.view.mixes_loading = true;
        let api = self.api.clone();
        let auth = self.auth_rev;
        self.task(async move { Ok(api.mixes().await) }, move |a, r| {
            a.view.mixes_loading = false;
            if a.auth_rev == auth {
                a.view.mixes = r.unwrap_or_default();
            }
        });
    }

    pub(super) fn music_mixes(&mut self, ui: &mut Ui) {
        if self.view.mixes_loading {
            label(ui, "Загружаем подборки…", 13., false, ink_dim());
            return;
        }
        if self.view.mixes.is_empty() {
            self.genre_picker(ui);
            return;
        }
        label(ui, "Подборки музыки", 21., true, ink());
        ui.add_space(12.);
        let count = self.view.mixes.len();
        let width = ui.available_width();
        let cols = count.min(((width + 12.) / 130.).floor().max(1.) as usize);
        let cell = width / cols as f32;
        let mut clicked = None;
        for start in (0..count).step_by(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.;
                for i in start..(start + cols).min(count) {
                    let mix = &self.view.mixes[i];
                    let title = mix.title.clone();
                    let url = mix.cover.clone();
                    let texture = if self.prefs.show_covers {
                        url.as_deref().and_then(|u| self.art(u))
                    } else {
                        None
                    };
                    if mix_tile(ui, cell, &title, texture, self.accent()) {
                        clicked = Some(i)
                    }
                }
            });
        }
        ui.add_space(16.);
        if let Some(index) = clicked {
            let item = self.view.mixes[index].clone();
            self.open(Page::Mix(item.target), &item.title);
        }
    }
}

mod shelves;
fn mix_tile(
    ui: &mut Ui,
    cell: f32,
    title: &str,
    texture: Option<TextureId>,
    accent: Color32,
) -> bool {
    let side = (cell * 0.68).min(146.);
    let (slot, response) = ui.allocate_exact_size(vec2(cell, side + 45.), Sense::click());
    let hover = response.hovered() || response.has_focus();
    let p = ui.painter();
    let center = slot.center_top() + vec2(0., side * 0.5 + 10. - if hover { 3. } else { 0. });
    let radius = studio::corners().covers;
    for (offset, scale, opacity) in [(8., 0.84, 0.28), (4., 0.93, 0.52), (0., 1., 1.)] {
        let size = Vec2::splat(side * scale);
        let rect = Rect::from_center_size(center - vec2(0., offset + (side - size.y) * 0.5), size);
        if let Some(id) = texture {
            Image::new((id, size))
                .corner_radius(radius)
                .tint(Color32::WHITE.gamma_multiply(opacity))
                .paint_at(ui, rect);
        } else {
            p.rect_filled(
                rect,
                radius,
                surface().lerp_to_gamma(accent, 0.27 - opacity * 0.18),
            );
            if offset == 0. {
                p.text(
                    center,
                    Align2::CENTER_CENTER,
                    MUSIC_NOTES_SIMPLE,
                    font(side * 0.31, false),
                    accent,
                );
            }
        }
    }
    let fg = if hover { accent } else { ink() };
    let galley = WidgetText::from(
        RichText::new(title)
            .font(font(if cell < 148. { 14. } else { 17. }, true))
            .color(fg),
    )
    .into_galley(
        ui,
        Some(TextWrapMode::Truncate),
        cell - 6.,
        FontSelection::Default,
    );
    p.galley(
        slot.center_bottom() - vec2(galley.size().x / 2., 28.),
        galley,
        fg,
    );
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(title)
        .clicked()
}

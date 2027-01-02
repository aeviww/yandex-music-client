use super::*;
impl App {
    pub(super) fn station_name(&self) -> &str {
        self.wave_station_choices()
            .find(|(id, _)| *id == self.view.station)
            .map_or("Моя волна", |(_, name)| name)
    }
    pub(super) fn wave_page(&mut self, ui: &mut Ui) {
        self.wave(ui);
        ui.add_space(9.);
        let mut selected = None;
        let mut visible = Vec::new();
        ScrollArea::horizontal()
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .id_salt("radio")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (id, name) in self.wave_station_choices() {
                        let active = id == self.view.station;
                        let width = ui
                            .painter()
                            .layout_no_wrap(name.to_owned(), font(13., active), ink())
                            .size()
                            .x
                            + 28.;
                        let (r, res) = ui.allocate_exact_size(vec2(width, 32.), Sense::click());
                        if ui.is_rect_visible(r) {
                            if let Some(reference) = self.view.wheel.items.iter().find(|item| item.station.as_deref() == Some(id)).and_then(|item| item.feedback.clone()) {
                                visible.push(reference);
                            }
                        }
                        ui.painter().rect_filled(
                            r,
                            16.,
                            if active {
                                ink()
                            } else if res.hovered() {
                                surface_hover()
                            } else {
                                surface()
                            },
                        );
                        ui.painter().text(
                            r.center(),
                            Align2::CENTER_CENTER,
                            name,
                            font(13., active),
                            if active { background() } else { ink_dim() },
                        );
                        if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                            selected = Some(id.to_owned())
                        }
                    }
                });
            });
        for reference in visible {
            self.view.wheel.feedback(Some(&reference), false);
        }
        if let Some(notice) = self.view.wheel.notice {
            label(ui, notice, 12., false, ink_dim());
        }
        if let Some(id) = selected {
            let reference = self.view.wheel.items.iter().find(|item| item.station.as_ref() == Some(&id)).and_then(|item| item.feedback.clone());
            self.view.wheel.feedback(reference.as_ref(), true);
            let name = self
                .wave_station_choices()
                .find(|(station, _)| *station == id)
                .map_or_else(|| "Моя волна".to_owned(), |(_, name)| name.to_owned());
            self.open_station(id, &name);
            return;
        }
        ui.add_space(16.);
        line(ui);
        if ui.available_width() >= 555.
            && self.content.station.is_some()
            && !self.content.tracks.is_empty()
        {
            let width = ((ui.available_width() - 36.) * 0.45).max(1.);
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(vec2(width, 0.), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(width);
                    self.wave_options(ui);
                });
                ui.add_space(24.);
                ui.vertical(|ui| self.wave_queue(ui));
            });
        } else {
            self.wave_options(ui);
            self.wave_queue(ui)
        }
    }
    fn wave_queue(&mut self, ui: &mut Ui) {
        heading(ui, "Очередь");
        for i in 0..self.content.tracks.len() {
            let (r, res) = ui.allocate_exact_size(vec2(ui.available_width(), 44.), Sense::click());
            if !ui.is_rect_visible(r) {
                continue;
            }
            let track = self.content.tracks[i].clone();
            let active = self.current().is_some_and(|t| t.id == track.id);
            if active || res.hovered() {
                ui.painter().rect_filled(r, 9., surface());
            }
            if let Some(id) = track.cover_url.as_deref().and_then(|s| self.art(s)) {
                Image::new((id, Vec2::splat(32.)))
                    .corner_radius(7.)
                    .paint_at(
                        ui,
                        Rect::from_center_size(r.left_center() + vec2(24., 0.), Vec2::splat(32.)),
                    )
            }
            let p = ui.painter().with_clip_rect(
                ui.clip_rect()
                    .intersect(Rect::from_min_max(r.min, r.max - vec2(52., 0.))),
            );
            p.text(
                r.left_center() + vec2(52., -8.),
                Align2::LEFT_CENTER,
                &track.title,
                font(13., true),
                if active { self.accent() } else { ink() },
            );
            p.text(
                r.left_center() + vec2(52., 8.),
                Align2::LEFT_CENTER,
                artist(&track),
                font(12., false),
                ink_dim(),
            );
            ui.painter().text(
                r.right_center() - vec2(8., 0.),
                Align2::RIGHT_CENTER,
                clock(track.duration_ms.unwrap_or_default()),
                font(11., false),
                ink_dim(),
            );
            let text_click = res
                .interact_pointer_pos()
                .filter(|p| p.x >= r.left() + 52. && p.x < r.right() - 52.);
            if res.clicked() {
                if let Some(p) = text_click {
                    if self.route_text(&track, p.y < r.center().y) {
                        return;
                    }
                }
                if active {
                    self.toggle()
                } else {
                    self.start(i)
                }
            }
            if self.track_menu(res.on_hover_cursor(CursorIcon::PointingHand), &track, None) {
                return;
            }
        }
    }
}

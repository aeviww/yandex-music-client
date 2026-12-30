mod strip;
pub(super) use strip::strip_layout;
use super::*;
fn bar_impl(
    ui: &mut Ui,
    w: f32,
    value: f32,
    c: Color32,
    seek: bool,
    custom: Option<studio::Rail<'_>>,
) -> (Option<f32>, Response) {
    let w = w.max(1.);
    let (r, response) = ui.allocate_exact_size(vec2(w, 16.), Sense::click_and_drag());
    let pointer = response
        .interact_pointer_pos()
        .or_else(|| {
            if response.drag_stopped() {
                ui.input(|i| i.pointer.latest_pos())
            } else {
                None
            }
        })
        .map(|v| ((v.x - r.left()) / w).clamp(0., 1.));
    let f =
        if response.is_pointer_button_down_on() || response.drag_stopped() || response.clicked() {
            pointer.unwrap_or(value)
        } else {
            value
        }
        .clamp(0., 1.);
    if let Some(rail) = custom {
        rail.paint(ui, r, f, c);
    } else {
        let p = pos2(r.left() + w * f, r.center().y);
        let rail = Rect::from_min_size(r.left_center() - vec2(0., 2.), vec2(w, 4.));
        ui.painter().rect_filled(rail, 2., Color32::from_gray(50));
        if f > 0. {
            ui.painter()
                .rect_filled(Rect::from_min_size(rail.min, vec2(w * f, 4.)), 2., c);
        }
        ui.painter()
            .circle_filled(p, if seek || response.hovered() { 7. } else { 6. }, c);
    }
    let value = if !seek || response.clicked() || response.drag_stopped() {
        pointer
    } else {
        None
    };
    (value, response)
}
impl App {
    pub(super) fn transport_play(&mut self, ui: &mut Ui, accent: Color32, size: f32) {
        let loading = self.track_loading();
        let symbol = if loading {
            ""
        } else if self.playing() {
            PAUSE_FILL
        } else {
            PLAY_FILL
        };
        let title = if self.player.loading {
            "Загрузка трека"
        } else if loading {
            "Буферизация"
        } else if self.playing() {
            "Пауза"
        } else {
            "Воспроизвести"
        };
        let glyph = accent_text(accent);
        let play = if self.studio.design(&self.prefs).is_some() {
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
            let radius = studio::corners().play;
            if let Some(texture) = self.studio.button(ui.ctx(), &self.prefs) {
                Image::new((texture, rect.size()))
                    .corner_radius(radius)
                    .paint_at(ui, rect);
                if self.prefs.local_style.design.show_play_icon {
                    studio::paint_glyph(ui, rect, symbol);
                }
            } else {
                ui.painter().rect_filled(rect, radius, accent);
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    symbol,
                    font(16., false),
                    glyph,
                );
            }
            response.on_hover_cursor(CursorIcon::PointingHand)
        } else {
            btn(ui, symbol, size, size, accent, glyph, 16.)
        }
        .on_hover_text(title);
        play.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, title));
        if loading {
            self.paint_loading_arc(ui, play.rect.center(), size * 0.235, glyph);
        }
        if play.clicked() {
            self.toggle();
        }
    }

    pub(super) fn paint_loading_arc(&self, ui: &Ui, center: Pos2, radius: f32, glyph: Color32) {
        let time = if self.prefs.motion {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
            ui.input(|input| input.time) as f32
        } else {
            0.
        };
        ui.painter().circle_stroke(
            center,
            radius,
            Stroke::new(1.7_f32, glyph.gamma_multiply(0.23)),
        );
        let tau = std::f32::consts::TAU;
        let start = time * tau * 0.85;
        let sweep = tau * (0.25 + 0.22 * (1. + (time * tau * 0.62).sin()));
        let points = (0..=24)
            .map(|step| {
                let angle = start + step as f32 / 24. * sweep;
                let (y, x) = angle.sin_cos();
                center + vec2(x, y) * radius
            })
            .collect();
        ui.painter()
            .add(egui::Shape::line(points, Stroke::new(1.8_f32, glyph)));
    }

    pub(super) fn transport_seek(&mut self, ui: &mut Ui, width: f32, position: i64, duration: i64) {
        let accent = self.accent();
        if self.player.loading {
            let (rect, _) = ui.allocate_exact_size(vec2(width.max(1.), 16.), Sense::hover());
            let rail = Rect::from_center_size(rect.center(), vec2(rect.width(), 4.));
            ui.painter().rect_filled(rail, 2., divider());
            let phase = if self.prefs.motion {
                ui.input(|input| input.time).rem_euclid(1.15) as f32 / 1.15
            } else {
                0.5
            };
            let segment = rail.width() * 0.24;
            let left = rail.left() + phase * (rail.width() + segment) - segment;
            let progress =
                Rect::from_min_size(pos2(left, rail.top()), vec2(segment, rail.height()))
                    .intersect(rail);
            if progress.is_positive() {
                ui.painter().rect_filled(progress, 2., accent);
            }
        } else {
            let mut bands = [0.; 32];
            if self.prefs.motion
                && self.playing()
                && self
                    .studio
                    .design(&self.prefs)
                    .is_some_and(|d| d.shape == studio::Shape::Spectrum)
            {
                for (value, band) in bands.iter_mut().zip(&self.meter.spectrum) {
                    *value = f32::from_bits(band.load(std::sync::atomic::Ordering::Relaxed));
                }
                ui.ctx().request_repaint_after(Duration::from_millis(32));
            }
            let rail = self.studio.rail(ui.ctx(), &self.prefs, &bands);
            let fraction = position as f32 / duration.max(1) as f32;
            if let Some(value) = bar_impl(ui, width, fraction, accent, true, rail).0 {
                if duration > 0 {
                    self.seek_to((value * duration as f32) as i64);
                }
            }
        }
    }

    fn player_spectrum(&mut self, ui: &Ui, r: Rect) {
        if self.prefs.theme == "custom" && !self.prefs.local_style.design.spectrum_backdrop {
            return;
        }
        if !self.prefs.motion {
            return;
        }
        let playing = self.playing();
        let gain = if self.player.muted {
            0.
        } else {
            self.prefs.volume.clamp(0., 1.)
        };
        let dt = ui.input(|i| i.stable_dt.clamp(0.001, 0.08));
        let attack = 1. - (1. - 0.42_f32).powf(dt * 60.);
        let release = 1. - (1. - 0.08_f32).powf(dt * 60.);
        let mut visible = false;
        for (amplitude, band) in self.view.spectrum.iter_mut().zip(&self.meter.spectrum) {
            let target = if playing {
                let raw =
                    f32::from_bits(band.load(std::sync::atomic::Ordering::Relaxed)).clamp(0., 1.);
                raw * raw * gain
            } else {
                0.
            };
            *amplitude += (target - *amplitude) * if target > *amplitude { attack } else { release };
            visible |= *amplitude > 0.002;
        }
        if !playing && !visible {
            return;
        }
        let bars = ((r.width() / 16.).round() as usize).clamp(24, 72);
        let gap = 2.;
        let bar_w = ((r.width() - gap * (bars - 1) as f32) / bars as f32).max(1.);
        let fg = ink();
        let last = (self.view.spectrum.len() - 1) as f32;
        for i in 0..bars {
            let band = i as f32 / (bars - 1).max(1) as f32 * last;
            let lower = band.floor() as usize;
            let upper = (lower + 1).min(self.view.spectrum.len() - 1);
            let amplitude = egui::lerp(
                self.view.spectrum[lower]..=self.view.spectrum[upper],
                band.fract(),
            );
            if amplitude <= 0.002 {
                continue;
            }
            let height = (amplitude * r.height()).max(2.);
            let x = r.left() + i as f32 * (bar_w + gap);
            let alpha = (0.04 + amplitude * 0.17).clamp(0., 1.);
            ui.painter().rect_filled(
                Rect::from_min_size(pos2(x, r.bottom() - height), vec2(bar_w, height)),
                0.,
                fg.gamma_multiply(alpha),
            );
        }
        ui.ctx().request_repaint_after(Duration::from_millis(16));
    }
}

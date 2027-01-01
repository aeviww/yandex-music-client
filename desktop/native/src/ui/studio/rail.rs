use super::*;
use std::ops::RangeInclusive;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct RailStyle {
    shape: Shape,
    round: bool,
    thickness: u8,
    amplitude: u8,
    waves: u8,
    knob_size: u8,
    progress: Option<[u8; 3]>,
    rail: Option<[u8; 3]>,
}
macro_rules! style_from {
    ($source:ty) => {
        impl From<&$source> for RailStyle {
            fn from(s: &$source) -> Self {
                Self {
                    shape: s.shape,
                    round: s.round,
                    thickness: s.thickness,
                    amplitude: s.amplitude,
                    waves: s.waves,
                    knob_size: s.knob_size,
                    progress: s.progress,
                    rail: s.rail,
                }
            }
        }
    };
}
style_from!(Design);
style_from!(layout::Volume);
impl layout::Volume {
    pub fn level(muted: bool, volume: f32) -> f32 {
        if muted {
            0.
        } else {
            volume.clamp(0., 1.)
        }
    }
    pub fn rail<'a>(&self, spectrum: &'a [f32; 32], marker: Option<TextureId>) -> Rail<'a> {
        Rail {
            effects: Default::default(),
            style: self.into(),
            spectrum,
            marker,
        }
    }
}
pub struct Rail<'a> {
    pub effects: effects::Effects,
    pub style: RailStyle,
    pub spectrum: &'a [f32; 32],
    pub marker: Option<TextureId>,
}

impl Rail<'_> {
    pub fn paint(&self, ui: &Ui, r: Rect, f: f32, accent: Color32) {
        self.paint_range(ui, r, 0.0..=f, accent, true);
    }

    pub fn paint_loading(&self, ui: &Ui, r: Rect, phase: f32, accent: Color32) {
        let length = 0.24;
        let end = phase * (1. + length);
        let start = (end - length).clamp(0., 1.);
        self.paint_range(ui, r, start..=end.min(1.), accent, false);
    }

    fn paint_range(
        &self,
        ui: &Ui,
        r: Rect,
        filled: RangeInclusive<f32>,
        accent: Color32,
        show_marker: bool,
    ) {
        let s = self.style;
        let thickness = s.thickness.clamp(1, 8) as f32;
        let amplitude = s.amplitude.min(7) as f32;
        let active = s.progress.map(rgb).unwrap_or(accent);
        let empty = s.rail.map(rgb).unwrap_or(track());
        let point = |t: f32| {
            let y = match s.shape {
                Shape::Arc => (std::f32::consts::PI * t).sin(),
                Shape::Wave => (std::f32::consts::TAU * t * s.waves.clamp(1, 12) as f32).sin(),
                _ => 0.,
            };
            pos2(r.left() + t * r.width(), r.center().y - amplitude * y)
        };
        if s.shape == Shape::Spectrum {
            let count = (r.width() / (thickness + 2.)).round().clamp(8., 128.) as usize;
            for i in 0..count {
                let t = (i as f32 + 0.5) / count as f32;
                let band = (t * 32.) as usize;
                let h = 2. + amplitude * 2. * self.spectrum[band].clamp(0., 1.).sqrt();
                ui.painter().rect_filled(
                    Rect::from_center_size(point(t), vec2(thickness, h)),
                    if s.round { thickness / 2. } else { 0. },
                    if filled.contains(&t) { active } else { empty },
                );
            }
        } else {
            let (start, end) = (*filled.start(), *filled.end());
            let segments = [(0., start, empty), (start, end, active), (end, 1., empty)];
            for (start, end, color) in segments {
                if start >= end {
                    continue;
                }
                if s.shape == Shape::Line {
                    ui.painter().rect_filled(
                        Rect::from_min_max(
                            point(start) - vec2(0., thickness / 2.),
                            point(end) + vec2(0., thickness / 2.),
                        ),
                        if s.round { thickness / 2. } else { 0. },
                        color,
                    );
                    continue;
                }
                let steps = ((end - start) * r.width()).ceil().clamp(8., 512.) as usize;
                if s.round {
                    for edge in [start, end] {
                        ui.painter()
                            .circle_filled(point(edge), thickness / 2., color);
                    }
                }
                let points = (0..=steps)
                    .map(|i| point(egui::lerp(start..=end, i as f32 / steps as f32)))
                    .collect();
                ui.painter()
                    .add(egui::Shape::line(points, Stroke::new(thickness, color)));
            }
        }
        let size = s.knob_size.min(24) as f32;
        if !show_marker || size == 0. {
            return;
        }
        let center = point(*filled.end());
        if let Some(texture) = self.marker {
            Image::new((texture, Vec2::splat(size)))
                .paint_at(ui, Rect::from_center_size(center, Vec2::splat(size)));
        } else if !self.effects.marker(ui, r, center, size, active) {
            ui.painter().circle_filled(center, size / 2., active);
        }
    }
}

#[test]
fn loading_segment_follows_the_wave() {
    let style = RailStyle::from(&Design {
        shape: Shape::Wave,
        round: false,
        ..Design::default()
    });
    let rail = Rail {
        effects: Default::default(),
        style,
        spectrum: &[0.; 32],
        marker: None,
    };
    let rect = Rect::from_min_size(pos2(24., 24.), vec2(200., 16.));
    let output = egui::Context::default().run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            rail.paint_loading(ui, rect, 0.5, Color32::RED);
        });
    });
    let paths: Vec<_> = output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Path(path) => Some(&path.points),
            egui::Shape::Circle(_) => panic!("loading rail drew a playhead"),
            _ => None,
        })
        .collect();
    assert_eq!(paths.len(), 3);
    let segment = paths[1];
    assert!((segment[0].x - (rect.left() + rect.width() * 0.38)).abs() < 0.01);
    assert!(segment.iter().any(|point| point.y > rect.center().y + 3.));
    assert!(segment.iter().any(|point| point.y < rect.center().y - 3.));
}

#[test]
fn muted_level_and_rail_match_strip() {
    let mut v = layout::Volume::default();
    v.shape = Shape::Wave;
    v.knob_size = 23;
    let r = v.rail(&[0.; 32], None);
    assert!(r.style.shape == Shape::Wave && r.style.knob_size == 23);
    assert_eq!(layout::Volume::level(true, 0.72), 0.);
    assert_eq!(layout::Volume::level(false, 0.72), 0.72);
}

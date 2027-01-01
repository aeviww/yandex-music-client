use super::super::theme::rgb;
use super::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scene {
    #[default]
    None,
    Snow,
    Orbit,
    Petals,
    Fireflies,
    Rain,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Effects {
    pub scene: Scene,
    pub density: u8,
    pub speed: u8,
    pub opacity: u8,
    pub animate: bool,
    pub panels: bool,
    pub marker: bool,
    pub hero: bool,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            scene: Scene::None,
            density: 55,
            speed: 100,
            opacity: 75,
            animate: true,
            panels: true,
            marker: true,
            hero: true,
        }
    }
}

fn flake(p: &Painter, center: Pos2, radius: f32, phase: f32, color: Color32) {
    let line = Stroke::new((radius * 0.145).clamp(0.85, 2.), color);
    for i in 0..6 {
        let angle = phase + i as f32 * TAU / 6.;
        let dir = Vec2::angled(angle) * radius;
        p.line_segment([center, center + dir], line);
        if radius >= 5. {
            for side in [-1., 1.] {
                let base = center + dir * 0.52;
                p.line_segment(
                    [
                        base,
                        base + Vec2::angled(angle + side * 0.92) * radius * 0.38,
                    ],
                    line,
                );
            }
        }
    }
}

// Pixel sprite sampled from the supplied image. Transparent pixels leave the
// current theme background visible.
const NYAN: [&str; 25] = [
    "          #######################",
    "         #bbbbbbbbbbbbbbbbbbbbbbb#",
    "        #bbbccccccccccccccccccbbb#",
    "        #bbbcppppppppppppppppbbbb#",
    "        #bbpppppppprppprppppppcbb#",
    "        #bppprppppppppppppppppppb#",
    "        #bpppppppppppppp##ppprpppb#",
    "        #bppppppppppppp#gg#prpppb#  ##",
    "        #bppppppppppppp#ggg#ppppb###gg#",
    "#####   #bpppppppprpppp#gggg#pppb#gggg#",
    "#ggg##  #bppppppppppppp#ggggg#####gggg#",
    "#gggg####bpppprpppppppp#gggggggggggggg#",
    "##ggg####bpppprppppppcp#gggggggggggggg#",
    " ###gg###bpppppppppr##gggggggggggggggg##",
    "  ###ggg#bprrppppppp##gggww#ggggggww#gg##",
    "    #####bpppppppppp##ggg###gggg#g###gg##",
    "       ##bppppppprpp##gccggggggggggggcc##",
    "       ##bpppppppppp##gccggggggggggggcc##",
    "        #bbpprppppppp#gccgg#gg##gg#ggcc#",
    "        #bbbcppppppppp#gggg########gggg#",
    "       ###bbbbbbbbbbbbb#gggggggggggggg#",
    "      ##################ggggggggggggg#",
    "     #gggg#  ########################",
    "     #ggg##  #ggg#       #gg#  #gg#",
    "     #####   #####       ####  ####",
];

fn nyan_cat(p: &Painter, center: Pos2, unit: f32, t: f32, trail: f32) {
    let start = (center - vec2(20., 12.) * unit).round();
    let rainbow = [
        [255, 13, 30],
        [255, 152, 0],
        [255, 244, 0],
        [73, 226, 0],
        [0, 159, 255],
        [97, 52, 255],
    ];
    let count = (trail / unit).floor().clamp(0., 180.) as usize;
    for i in 0..count {
        let shift = (((i / 9) as f32 + (t * 8.).floor() * 0.5).sin() * 1.8).round();
        for (j, color) in rainbow.iter().enumerate() {
            let at = start + vec2(9. - i as f32, 4. + j as f32 * 2.8 + shift) * unit;
            p.rect_filled(
                Rect::from_min_size(at, vec2(unit + 0.1, unit * 2.8 + 0.1)),
                0.,
                rgb(*color),
            );
        }
    }

    let stride = ((t * 10.).floor() as usize % 4) as f32;
    let blink = t.rem_euclid(4.3) > 4.15;
    for (y, row) in NYAN.iter().enumerate() {
        for (x, pixel) in row.bytes().enumerate() {
            let color = match pixel {
                b'#' => [14, 11, 17],
                b'b' => [255, 209, 147],
                b'c' if x > 21 && y > 15 => [252, 157, 167],
                b'c' => [255, 172, 216],
                b'p' => [255, 150, 247],
                b'r' => [255, 64, 162],
                b'g' => [153, 153, 153],
                b'w' if blink => [14, 11, 17],
                b'w' => [255, 255, 255],
                _ => continue,
            };
            let foot = if y >= 23 {
                if x < 19 {
                    stride
                } else {
                    -stride
                }
            } else {
                0.
            };
            p.rect_filled(
                Rect::from_min_size(
                    start + vec2(x as f32 + foot, y as f32) * unit,
                    Vec2::splat(unit + 0.1),
                ),
                0.,
                rgb(color),
            );
        }
    }
}

impl Effects {
    pub fn valid(self) -> bool {
        self.opacity <= 100 && self.density <= 100 && (10..=200).contains(&self.speed)
    }
    pub fn active(mut self, motion: bool) -> Self {
        self.animate &= motion;
        self
    }
    fn time(self, ui: &Ui) -> f32 {
        if !self.animate {
            return 0.;
        }
        ui.ctx().request_repaint_after(Duration::from_millis(33));
        (ui.input(|i| i.time) * f64::from(self.speed) / 100.) as f32
    }
    pub fn paint(self, ui: &Ui, r: Rect, panel: bool) {
        if self.scene == Scene::None
            || (panel && !self.panels)
            || self.density == 0
            || self.opacity == 0
            || !r.is_positive()
            || !ui.is_rect_visible(r)
        {
            return;
        }
        let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        let t = self.time(ui);
        let count = (r.area() * self.density as f32 / 330000.).ceil().min(220.) as usize;
        let opacity = self.opacity as f32 * if panel { 0.005 } else { 0.01 };
        for i in 0..count {
            let seed = i as f32 + 1.;
            let depth = (seed * 0.618034).fract();
            let phase = seed * 31.7;
            let speed = 10. + depth * 33.;
            let (dx, dy) = match self.scene {
                Scene::Orbit => (-t * speed * 0.25, 0.),
                Scene::Rain => (-t * speed, t * 4. * speed),
                Scene::Fireflies => ((phase + t * 0.7).sin() * 20., -t * speed * 0.38),
                _ => ((phase + t * 0.8).sin() * 11. + t * 5., t * speed),
            };
            let at = r.min
                + vec2(
                    (seed * 0.754878 * r.width() + dx).rem_euclid(r.width() + 20.) - 10.,
                    (seed * 0.56984 * r.height() + dy).rem_euclid(r.height() + 20.) - 10.,
                );
            let a = opacity * (0.32 + depth * 0.6);
            let pulse = 0.65 + 0.35 * (phase + t * 2.).sin();
            let c = |color| rgb(color).gamma_multiply(a);
            match self.scene {
                Scene::Snow if i % 7 == 0 => {
                    flake(&p, at, 4. + depth * 4., t * 0.4 + phase, c([212, 248, 255]))
                }
                Scene::Snow => {
                    p.circle_filled(at, 0.65 + depth * 1.35, c([229, 245, 255]));
                }
                Scene::Orbit => {
                    let color = c([213, 201, 255]).gamma_multiply(pulse);
                    let size = if i % 5 == 0 { 3.5 * pulse } else { 1. };
                    for dir in [Vec2::X, Vec2::Y] {
                        p.line_segment(
                            [at - dir * size, at + dir * size],
                            Stroke::new(1.3_f32, color),
                        );
                    }
                }
                Scene::Rain => {
                    p.line_segment(
                        [at, at + vec2(-2., 8.) * (depth + 0.5)],
                        Stroke::new(0.9_f32, c([131, 210, 255])),
                    );
                }
                Scene::Petals => {
                    let v = Vec2::angled(phase + t * 1.7) * (1.5 + depth * 2.);
                    p.line_segment(
                        [at - v, at + v],
                        Stroke::new(1.6 + pulse * 2., c([255, 155, 201])),
                    );
                }
                Scene::Fireflies => {
                    let color = c([223, 255, 124]).gamma_multiply(pulse);
                    p.circle_filled(at, 6., color.gamma_multiply(0.17));
                    p.circle_filled(at, 1.8, color);
                }
                Scene::None => {}
            }
        }
    }
    /// Theme decorations drawn over the wave.
    pub fn hero(self, ui: &Ui, r: Rect) {
        if !self.hero || !matches!(self.scene, Scene::Orbit | Scene::Snow) || !ui.is_rect_visible(r) {
            return;
        }
        let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        let t = self.time(ui);
        if self.scene == Scene::Orbit {
            let unit = (r.width() / 290.).clamp(1.3, 3.8);
            let at = pos2(
                r.left() + r.width() * (0.2 + 0.08 * (t * 0.52).sin()),
                r.top() + r.height() * 0.32 + (t * 1.9).sin() * 7.,
            );
            nyan_cat(&p, at, unit, t, r.width() * 0.27);
        } else if self.scene == Scene::Snow {
            let mut last = r.min;
            for i in 0..=48 {
                let f = i as f32 / 48.;
                let at = r.min + vec2(r.width() * f, 5. + (f * TAU * 1.5).sin().abs() * 20.);
                if i > 0 {
                    p.line_segment(
                        [last, at],
                        Stroke::new(1.0_f32, Color32::from_rgb(46, 102, 97)),
                    );
                }
                if i % 2 == 1 {
                    let c = rgb([[255, 204, 121], [132, 246, 225], [255, 128, 138]][i % 3])
                        .gamma_multiply(0.78 + 0.22 * (t * 2. + i as f32).sin());
                    p.circle_filled(at, 7., c.gamma_multiply(0.1));
                    p.circle_filled(at, 2.4, c);
                }
                last = at;
            }
        }
    }
    pub fn marker(self, ui: &Ui, r: Rect, at: Pos2, size: f32, color: Color32) -> bool {
        if size <= 0. || !self.marker || self.scene == Scene::None {
            return false;
        }
        let t = self.time(ui);
        let p = ui.painter();
        let size = if matches!(self.scene, Scene::Snow | Scene::Orbit) {
            size.max(16.)
        } else {
            size
        };
        match self.scene {
            Scene::Snow => flake(p, at, size * 0.48, t * 0.62, color),
            Scene::Orbit => {
                let unit = size.max(28.) / 41.;
                let trail = (at.x - r.left() - 11. * unit).clamp(0., 88.);
                nyan_cat(p, at, unit, t, trail);
            }
            Scene::Petals => {
                for i in 0..5 {
                    p.circle_filled(
                        at + Vec2::angled(t * 0.6 + i as f32 * TAU / 5.) * size * 0.26,
                        size * 0.2,
                        color,
                    );
                }
                p.circle_filled(at, size * 0.12, rgb([255, 231, 151]));
            }
            Scene::Fireflies => {
                p.circle_filled(at, size * 0.55, color.gamma_multiply(0.28));
                p.circle_filled(at, size * (0.27 + 0.06 * (t * 3.).sin()), color);
            }
            Scene::Rain => {
                p.add(egui::Shape::convex_polygon(
                    vec![
                        at - Vec2::Y * size * 0.5,
                        at + Vec2::X * size * 0.35,
                        at + Vec2::Y * size * 0.5,
                        at - Vec2::X * size * 0.35,
                    ],
                    color,
                    Stroke::NONE,
                ));
            }
            Scene::None => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scene_respects_motion_preferences_and_limits() {
        let fx = Effects {
            scene: Scene::Snow,
            ..Effects::default()
        };
        assert!(fx.valid());
        assert!(!fx.active(false).animate);
        assert!(!fx.active(false).active(true).animate);
        assert!(!Effects { speed: 9, ..fx }.valid());
        assert!(!Effects { opacity: 101, ..fx }.valid());
        assert!(!Effects { density: 101, ..fx }.valid());
    }
}

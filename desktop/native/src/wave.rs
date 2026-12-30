use super::*;
pub type Palette = [[f32; 3]; 3];
const BASE: Palette = [[82., 72., 255.], [240., 52., 164.], [255., 133., 52.]];
pub fn palette(img: &ColorImage) -> Palette {
    let mut points: Vec<_> = img
        .pixels
        .iter()
        .step_by((img.pixels.len() / 1200).max(1))
        .filter(|p| p.a() > 128 && p.r().max(p.g()).max(p.b()) > 45)
        .map(|p| [p.r() as f32, p.g() as f32, p.b() as f32])
        .collect();
    if points.len() < 3 {
        return BASE;
    }
    points.sort_by_key(|p| (p[0] + p[1] + p[2]) as usize);
    [0, 1, 2].map(|i| {
        let slice = &points[i * points.len() / 3..(i + 1) * points.len() / 3];
        [0, 1, 2].map(|k| slice.iter().map(|p| p[k]).sum::<f32>() / slice.len() as f32)
    })
}
#[derive(Default)]
pub struct Wave {
    texture: Option<TextureHandle>,
    colors: Option<Palette>,
    phase: f32,
    energy: f32,
    kick: f32,
    mids: f32,
    air: f32,
    baseline: f32,
    last: f32,
    impulse: f32,
    beat: f64,
    previous: f64,
}
fn glow(d: f32, w: f32) -> f32 {
    let x = (d / w).powi(2);
    0.68 / (1. + x) + 0.32 / (1. + 16. * x)
}
fn render(w: usize, h: usize, wave: &Wave, colors: Palette) -> ColorImage {
    let mut pixels = vec![Color32::TRANSPARENT; w * h];
    let t = wave.phase;
    let kick = wave.kick;
    let swell = 0.16 + wave.energy * 0.07 + kick * 0.065;
    for x in 0..w {
        let u = x as f32 / (w - 1) as f32;
        let edge = (std::f32::consts::PI * u).sin();
        let twist = 11. * u + 1.4 * (6. * u - t).sin() + t;
        let flow = 0.47 + 0.06 * (9. * u - t * 1.3).sin();
        let a = flow + swell * twist.cos();
        let b = flow - swell * (twist * 0.84 + 1.2 + wave.mids * 0.6).sin();
        let c = flow + swell * (13. * u - t + twist.cos() * 0.8).sin();
        let spread = 0.085 + 0.046 * (twist - t * 1.6).cos() + wave.energy * 0.036 + kick * 0.03;
        let mix = (u + 0.13 * (twist * 0.75).sin()).clamp(0., 1.);
        let center = (u - 0.5) * 5.;
        for y in 0..h {
            let v = y as f32 / (h - 1) as f32;
            let blue = glow(v - a, spread) * (1. - mix);
            let pink = glow(v - b, 0.18 - spread * 0.58) * (0.62 + wave.mids * 0.28);
            let gold = glow(v - c, spread * 0.78) * mix;
            let light = blue + pink + gold + 0.001;
            let dy = (v - 0.5) * 5.;
            let dim = 1. - 0.8 / (1. + center * center + dy * dy);
            let fade = 1f32.min(edge * 2.4).min(v * 6.).min((1. - v) * 6.);
            let gain = (1.34 + wave.air * 0.4 + kick * 0.22) / light;
            let [r, g, b] = [0, 1, 2].map(|k| {
                ((colors[0][k] * blue + colors[1][k] * pink + colors[2][k] * gold) * gain) as u8
            });
            pixels[y * w + x] = Color32::from_rgba_unmultiplied(
                r,
                g,
                b,
                (255. * fade * dim * (light * (1.42 + kick * 0.45)).min(1.)) as u8,
            );
        }
    }
    ColorImage {
        size: [w, h],
        pixels,
    }
}
impl App {
    pub fn backdrop(&mut self, ui: &Ui, r: Rect) {
        self.backdrop_with_artwork(ui, r, None);
    }

    pub fn backdrop_with_artwork(&mut self, ui: &Ui, r: Rect, artwork: Option<&str>) {
        if !ui.is_rect_visible(r) {
            return;
        }
        let now = ui.input(|i| i.time);
        let running = self.playing() && self.prefs.motion;
        let target = self
            .current()
            .and_then(|t| t.cover_url.as_deref())
            .or(artwork)
            .and_then(|s| self.palettes.get(s))
            .copied()
            .unwrap_or_else(|| {
                self.studio
                    .design(&self.prefs)
                    .and_then(|d| d.progress)
                    .map_or(BASE, |tint| {
                        let [r, g, b] = tint.map(f32::from);
                        [
                            [r * 0.32, g * 0.5, b * 0.87],
                            [r * 0.8, g * 0.8, b * 0.8],
                            [r, g, b * 0.52],
                        ]
                    })
            });
        let [low, mids, air, level] = [0, 1, 2, 3].map(|k| {
            if running {
                f32::from_bits(self.meter.bands[k].load(std::sync::atomic::Ordering::Relaxed))
            } else {
                0.
            }
        });
        let w = &mut self.wave_fx;
        let dt = ((now - w.previous) as f32).min(0.08);
        w.previous = now;
        let blend = |speed: f32| 1. - (-dt * speed).exp();
        w.mids += (mids - w.mids) * blend(6.);
        w.air += (air - w.air) * blend(9.);
        w.baseline += (low - w.baseline) * blend(1.7);
        if low > 0.1
            && low > w.baseline * 1.16 + 0.02
            && low - w.last > 0.015
            && now - w.beat > 0.24
        {
            w.impulse = w
                .impulse
                .max(((low - w.baseline) * 3.4 + level * 0.3).min(1.));
            w.beat = now
        }
        w.last = low;
        w.impulse *= (-dt * 6.).exp();
        w.kick += (w.impulse - w.kick) * blend(22.);
        w.energy += (low * 0.65 + level * 0.35 - w.energy) * blend(5.);
        if self.prefs.motion {
            w.phase += dt * (0.29 + w.energy * 0.86 + w.kick * 1.6 + w.mids * 0.5)
        }
        let mut colors = w.colors.unwrap_or(target);
        let mut settling = false;
        for i in 0..3 {
            for k in 0..3 {
                let delta = target[i][k] - colors[i][k];
                if self.prefs.motion && delta.abs() > 0.4 {
                    colors[i][k] += delta * blend(2.4);
                    settling = true
                } else {
                    colors[i][k] = target[i][k]
                }
            }
        }
        let size = [
            (r.width() * 0.45).round().clamp(2., 384.) as usize,
            (r.height() * 0.45).round().clamp(2., 144.) as usize,
        ];
        let active = running || settling || w.energy > 0.003 || w.kick > 0.003;
        if active || w.colors != Some(colors) || w.texture.as_ref().map(|t| t.size()) != Some(size)
        {
            let image = render(size[0], size[1], w, colors);
            if let Some(tex) = &mut w.texture {
                tex.set(image, TextureOptions::LINEAR)
            } else {
                w.texture = Some(ui.ctx().load_texture("wave", image, TextureOptions::LINEAR))
            }
            w.colors = Some(colors);
        }
        if active {
            ui.ctx()
                .request_repaint_after(Duration::from_millis(if running { 15 } else { 48 }))
        }
        if let Some(t) = &w.texture {
            ui.painter().image(
                t.id(),
                r,
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                Color32::WHITE,
            );
        }
    }
}

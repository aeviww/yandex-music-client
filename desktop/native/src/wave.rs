use super::*;
use eframe::{egui_glow, glow};
use glow::HasContext as _;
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
pub struct Wave {
    /// Seconds since the last three beats: each one is a ripple.
    rings: [f32; 3],
    ring: usize,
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
    dropped: f64,
    previous: f64,
}
impl Default for Wave {
    fn default() -> Self {
        Self {
            rings: [9.; 3],
            ring: 0,
            colors: None,
            phase: 0.,
            energy: 0.,
            kick: 0.,
            mids: 0.,
            air: 0.,
            baseline: 0.,
            last: 0.,
            impulse: 0.,
            beat: 0.,
            dropped: 0.,
            previous: 0.,
        }
    }
}

/// What one frame of the shader needs.
#[derive(Clone, Copy)]
struct Frame {
    colors: Palette,
    phase: f32,
    sound: [f32; 4],
    rings: [f32; 3],
    strength: f32,
}

const VERTEX: &str = "
IN vec2 a_pos;
OUT vec2 v_uv;
void main() {
    v_uv = a_pos;
    gl_Position = vec4(a_pos, 0.0, 1.0);
}";

// Ink of light in still water. One soft cloud drifts along a slow current: noise bends the
// space twice, so it curls like ink and never repeats. Every beat drops a ripple in the
// middle that travels outwards and bends the cloud on its way. There is not one hard edge.
const FRAGMENT: &str = "
IN vec2 v_uv;
uniform vec2 u_size;
uniform float u_phase;
uniform vec4 u_sound;
uniform vec3 u_rings;
uniform float u_strength;
uniform vec3 u_low;
uniform vec3 u_mid;
uniform vec3 u_high;

float hash(vec2 p) {
    vec3 q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = p - i;
    vec2 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x),
               mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}
float cloud(vec2 p) {
    return 0.80 * noise(p) + 0.20 * noise(p * 1.93 + 17.1);
}
void main() {
    float wide = clamp(u_size.x / max(u_size.y, 1.0), 1.2, 4.5);
    vec2 p = vec2(v_uv.x * wide, v_uv.y);
    float t = u_phase;
    float energy = u_sound.x;
    float kick = u_sound.y;

    float crest = 0.0;
    float far = length(p * vec2(0.8, 1.0)) + 0.001;
    for (int i = 0; i < 3; i++) {
        float age = i == 0 ? u_rings.x : (i == 1 ? u_rings.y : u_rings.z);
        float reach = age * 1.9;
        float d = (far - reach) / (0.20 + age * 0.16);
        crest += exp(-d * d) * exp(-age * 1.7) * smoothstep(0.0, 0.12, age);
    }
    p += p / far * crest * -0.17;

    vec2 q = vec2(cloud(p * 0.72 + vec2(t * 0.16, t * 0.05)),
                  cloud(p * 0.72 + vec2(5.2 - t * 0.11, 1.3 + t * 0.09))) - 0.5;
    vec2 r = vec2(cloud(p * 0.74 + q * 1.9 + vec2(1.7 - t * 0.07, 9.2)),
                  cloud(p * 0.74 + q * 1.9 + vec2(8.3, 2.8 + t * 0.12))) - 0.5;
    float ink = cloud(p * vec2(0.55, 0.75) + r * 1.8 + vec2(t * 0.05, 0.0));

    float current = 0.26 * sin(p.x * 0.85 + t * 0.34) + 0.14 * sin(p.x * 1.7 - t * 0.47 + 1.9);
    float side = 1.0 - v_uv.x * v_uv.x;
    float body = (p.y - current * (0.5 + 0.5 * energy) + r.y * 1.15) / (0.40 + 0.17 * energy + 0.10 * kick);
    float mist = exp(-body * body * 0.55);
    float heart = exp(-body * body * 2.3) * smoothstep(0.26, 0.74, ink);
    float amount = mist * (0.24 + 0.58 * smoothstep(0.24, 0.80, ink)) + heart * (0.62 + 0.40 * energy);
    amount += crest * mist * 0.55;
    amount *= 1.0 + 0.30 * kick + 0.18 * u_sound.w * noise(p * 1.6 - t * 0.6);

    // Colours run into each other where the ink folds.
    float hue = clamp(0.5 + r.x * 2.1 + v_uv.x * 0.22 + 0.16 * sin(t * 0.21), 0.0, 1.0);
    vec3 tint = mix(mix(u_low, u_mid, smoothstep(0.0, 0.55, hue)), u_high, smoothstep(0.42, 1.0, hue));
    tint = mix(tint, vec3(1.0), clamp(heart * 0.20 + crest * 0.14, 0.0, 0.4));

    float fade = smoothstep(0.0, 0.62, side) * smoothstep(1.0, 0.30, abs(v_uv.y));
    // The title sits in the middle and has to stay readable.
    vec2 c = vec2(v_uv.x * wide * 0.62, v_uv.y * 1.7);
    float calm = 1.0 - 0.42 * exp(-dot(c, c) * 1.6);
    float k = fade * calm * u_strength;
    float light = 1.0 - exp(-amount * 1.25);
    vec3 color = tint * light * k;
    color += (hash(gl_FragCoord.xy) - 0.5) / 160.0 * k;
    float alpha = clamp(light * 0.80 * k, 0.0, 1.0);
    alpha = max(alpha, max(color.r, max(color.g, color.b)));
    RESULT = vec4(max(color, vec3(0.0)), min(alpha, 1.0));
}";

struct Program {
    program: glow::Program,
    array: glow::VertexArray,
}
impl Program {
    fn new(gl: &glow::Context) -> Result<Self, String> {
        let version = egui_glow::ShaderVersion::get(gl);
        let new = version.is_new_shader_interface();
        let source = |text: &str, vertex: bool| {
            let precision = if version.is_embedded() { "precision highp float;\n" } else { "" };
            let (input, output) = match (new, vertex) {
                (true, _) => ("in", "out"),
                (false, true) => ("attribute", "varying"),
                (false, false) => ("varying", "varying"),
            };
            let (declare, result) = if new && !vertex { ("out vec4 f_color;\n", "f_color") } else { ("", "gl_FragColor") };
            format!(
                "{}\n{precision}{declare}{}",
                version.version_declaration(),
                text.replace("IN ", &format!("{input} "))
                    .replace("OUT ", &format!("{output} "))
                    .replace("RESULT", result)
            )
        };
        unsafe {
            let program = gl.create_program()?;
            let mut shaders = Vec::new();
            for (kind, text) in [
                (glow::VERTEX_SHADER, source(VERTEX, true)),
                (glow::FRAGMENT_SHADER, source(FRAGMENT, false)),
            ] {
                let shader = gl.create_shader(kind)?;
                gl.shader_source(shader, &text);
                gl.compile_shader(shader);
                if !gl.get_shader_compile_status(shader) {
                    return Err(gl.get_shader_info_log(shader));
                }
                gl.attach_shader(program, shader);
                shaders.push(shader);
            }
            gl.bind_attrib_location(program, 0, "a_pos");
            gl.link_program(program);
            if !gl.get_program_link_status(program) {
                return Err(gl.get_program_info_log(program));
            }
            for shader in shaders {
                gl.detach_shader(program, shader);
                gl.delete_shader(shader);
            }
            // One triangle that covers the whole viewport.
            let points: Vec<u8> = [-1f32, -1., 3., -1., -1., 3.]
                .into_iter()
                .flat_map(f32::to_ne_bytes)
                .collect();
            let array = gl.create_vertex_array()?;
            gl.bind_vertex_array(Some(array));
            let buffer = gl.create_buffer()?;
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &points, glow::STATIC_DRAW);
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 8, 0);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            Ok(Self { program, array })
        }
    }
    fn paint(&self, gl: &glow::Context, size: [f32; 2], frame: Frame) {
        unsafe {
            gl.use_program(Some(self.program));
            let at = |name| gl.get_uniform_location(self.program, name);
            gl.uniform_2_f32(at("u_size").as_ref(), size[0], size[1]);
            gl.uniform_1_f32(at("u_phase").as_ref(), frame.phase);
            gl.uniform_1_f32(at("u_strength").as_ref(), frame.strength);
            let [a, b, c, d] = frame.sound;
            gl.uniform_4_f32(at("u_sound").as_ref(), a, b, c, d);
            let [a, b, c] = frame.rings;
            gl.uniform_3_f32(at("u_rings").as_ref(), a, b, c);
            for (name, color) in ["u_low", "u_mid", "u_high"].into_iter().zip(frame.colors) {
                let [r, g, b] = color.map(|v| v / 255.);
                gl.uniform_3_f32(at(name).as_ref(), r, g, b);
            }
            gl.enable(glow::BLEND);
            gl.blend_equation(glow::FUNC_ADD);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            gl.bind_vertex_array(Some(self.array));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_vertex_array(None);
        }
    }
}

thread_local! {
    // The callback always runs on the window thread. `None` inside means the driver refused.
    static PROGRAM: std::cell::OnceCell<Option<Program>> = const { std::cell::OnceCell::new() };
}

fn paint(rect: Rect, frame: Frame) -> Shape {
    Shape::Callback(PaintCallback {
        rect,
        callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
            let gl = painter.gl();
            PROGRAM.with(|cell| {
                let program = cell.get_or_init(|| {
                    Program::new(gl)
                        .inspect_err(|error| eprintln!("Волна: {error}"))
                        .ok()
                });
                if let Some(program) = program {
                    let size = info.viewport_in_pixels();
                    program.paint(gl, [size.width_px as f32, size.height_px as f32], frame);
                }
            });
        })),
    })
}

/// Dark covers would give a wave nobody can see.
fn vivid(colors: Palette) -> Palette {
    colors.map(|color| {
        let top = color.into_iter().fold(1f32, f32::max);
        let gain = (185. / top).clamp(1., 3.2);
        color.map(|v| (v * gain).min(255.))
    })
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
                let tint = self.prefs.design().progress.unwrap_or(self.prefs.accent);
                let [r, g, b] = tint.map(f32::from);
                [
                    [r * 0.32, g * 0.5, b * 0.87],
                    [r * 0.8, g * 0.8, b * 0.8],
                    [r, g, b * 0.52],
                ]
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
            // Ripples closer than this would merge into a flicker.
            if now - w.dropped > 0.42 {
                w.rings[w.ring] = 0.;
                w.ring = (w.ring + 1) % 3;
                w.dropped = now;
            }
            w.beat = now
        }
        w.last = low;
        w.rings = w.rings.map(|age| (age + dt).min(9.));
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
        w.colors = Some(colors);
        let active = running || settling || w.energy > 0.003 || w.kick > 0.003 || w.rings.iter().any(|age| *age < 3.);
        let frame = Frame {
            colors: vivid(colors),
            phase: w.phase,
            sound: [w.energy, w.kick, w.mids, w.air].map(|v| v.clamp(0., 1.)),
            rings: w.rings,
            strength: 1.,
        };
        ui.painter().add(paint(r, frame));
        if active {
            // Behind another window half of the frames is enough.
            let frame = if ui.input(|i| i.focused) { 16 } else { 33 };
            ui.ctx().request_repaint_after(Duration::from_millis(frame));
        } else if self.prefs.motion && ui.input(|i| i.focused) {
            // The wave keeps breathing while the music is paused.
            ui.ctx().request_repaint_after(Duration::from_millis(33));
        }
    }
}

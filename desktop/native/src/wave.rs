use super::*;
use eframe::{egui_glow, glow};
use glow::HasContext as _;
pub(crate) mod signal;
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
    colors: Option<Palette>,
    motion: signal::Motion,
}

impl Wave {
    pub fn shake(&mut self) {
        self.motion.ripple(0.90);
    }
}

/// What one frame of the shader needs.
#[derive(Clone, Copy)]
struct Frame {
    colors: Palette,
    phase: f32,
    sound: [f32; 4],
    climax: f32,
    rings: [f32; 3],
    weights: [f32; 3],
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
uniform float u_climax;
uniform vec3 u_rings;
uniform vec3 u_weights;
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
    float mids = u_sound.z;
    float air = u_sound.w;
    float swell = smoothstep(0.0, 1.0, u_climax);

    float crest = 0.0;
    float far = length(p * vec2(0.78, 1.0)) + 0.001;
    for (int i = 0; i < 3; i++) {
        float age = i == 0 ? u_rings.x : (i == 1 ? u_rings.y : u_rings.z);
        float weight = i == 0 ? u_weights.x : (i == 1 ? u_weights.y : u_weights.z);
        float reach = 0.06 + age * 2.2;
        float d = (far - reach) / (0.22 + age * 0.24);
        crest += weight * exp(-d * d - age * 2.7) * smoothstep(0.0, 0.22, age)
                 * (1.0 - smoothstep(0.65, 0.90, age));
    }
    p *= 1.0 - 0.035 * kick;
    p -= p / far * min(crest, 1.1) * 0.15;
    // At the high point of a phrase the larger folds open as one smooth swell.
    p.x *= 1.0 - 0.10 * swell;
    vec2 q = vec2(cloud(p * 0.72 + vec2(t * 0.16, t * 0.05)),
                  cloud(p * 0.72 + vec2(5.2 - t * 0.11, 1.3 + t * 0.09))) - 0.5;
    vec2 r = vec2(cloud(p * 0.74 + q * 1.9 + vec2(1.7 - t * 0.07, 9.2)),
                  cloud(p * 0.74 + q * 1.9 + vec2(8.3, 2.8 + t * 0.12))) - 0.5;
    float ink = cloud(p * vec2(0.55, 0.75) + r * 1.8 + vec2(t * 0.05, 0.0));

    float current = (0.26 + 0.11 * swell) * sin(p.x * 0.85 + t * 0.34) + 0.14 * sin(p.x * 1.7 - t * 0.47 + 1.9);
    float side = 1.0 - v_uv.x * v_uv.x;
    float body = (p.y - current * (0.54 + 0.55 * mids) + r.y * 1.15) / (0.35 + 0.17 * energy + 0.085 * kick + 0.26 * swell);
    float mist = exp(-body * body * 0.55);
    float heart = exp(-body * body * 2.3) * smoothstep(0.26, 0.74, ink);
    float amount = mist * (0.24 + 0.58 * smoothstep(0.24, 0.80, ink)) + heart * (0.62 + 0.40 * energy);
    amount += crest * (0.08 + 0.48 * mist) + swell * (0.32 * mist + 0.32 * heart);
    amount *= 1.0 + 0.20 * kick + 0.12 * air * noise(p * 2.1 - t * 0.6);

    // Colours run into each other where the ink folds.
    float hue = clamp(0.5 + r.x * (2.1 + 0.75 * swell) + v_uv.x * 0.22 + 0.16 * sin(t * 0.21), 0.0, 1.0);
    vec3 tint = mix(mix(u_low, u_mid, smoothstep(0.0, 0.55, hue)), u_high, smoothstep(0.42, 1.0, hue));
    tint = mix(tint, vec3(1.0), clamp(heart * (0.16 + air * 0.12) + crest * 0.12, 0.0, 0.4));

    float fade = smoothstep(0.0, 0.62, side) * (1.0 - smoothstep(0.30, 1.0, abs(v_uv.y)));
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
    uniforms: [Option<glow::UniformLocation>; 10],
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
            let uniforms = [
                "u_size", "u_phase", "u_strength", "u_sound", "u_climax", "u_rings", "u_weights",
                "u_low", "u_mid", "u_high",
            ].map(|name| gl.get_uniform_location(program, name));
            Ok(Self { program, array, uniforms })
        }
    }
    fn paint(&self, gl: &glow::Context, size: [f32; 2], frame: Frame) {
        unsafe {
            gl.use_program(Some(self.program));
            let [viewport, phase, strength, sound, climax, rings, weights, low, mid, high] =
                &self.uniforms;
            gl.uniform_2_f32(viewport.as_ref(), size[0], size[1]);
            gl.uniform_1_f32(phase.as_ref(), frame.phase);
            gl.uniform_1_f32(strength.as_ref(), frame.strength);
            let [a, b, c, d] = frame.sound;
            gl.uniform_4_f32(sound.as_ref(), a, b, c, d);
            gl.uniform_1_f32(climax.as_ref(), frame.climax);
            let [a, b, c] = frame.rings;
            gl.uniform_3_f32(rings.as_ref(), a, b, c);
            let [a, b, c] = frame.weights;
            gl.uniform_3_f32(weights.as_ref(), a, b, c);
            for (location, color) in [low, mid, high].into_iter().zip(frame.colors) {
                let [r, g, b] = color.map(|v| v / 255.);
                gl.uniform_3_f32(location.as_ref(), r, g, b);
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
        let motion = self.prefs.motion;
        let audible = motion && self.playing() && !self.player.muted && self.prefs.volume > 0.;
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
        let w = &mut self.wave_fx;
        let dt = w.motion.dt(now);
        if motion {
            w.motion.update(dt, self.meter.wave.sample(), audible, self.player.serial);
        } else {
            w.motion.reset();
        }
        let mut colors = w.colors.unwrap_or(target);
        let mut settling = false;
        let color_step = 1. - (-dt / 0.40).exp();
        for i in 0..3 {
            for k in 0..3 {
                let delta = target[i][k] - colors[i][k];
                if motion && delta.abs() > 0.4 {
                    colors[i][k] += delta * color_step;
                    settling = true
                } else {
                    colors[i][k] = target[i][k]
                }
            }
        }
        w.colors = Some(colors);
        let moving = w.motion.moving();
        let frame = Frame {
            colors: vivid(colors),
            phase: w.motion.phase,
            sound: w.motion.sound,
            climax: w.motion.climax,
            rings: w.motion.rings,
            weights: w.motion.weights,
            strength: 1.,
        };
        ui.painter().add(paint(r, frame));
        if motion && (audible || settling || moving) {
            // Poll for a new onset on quiet sections too, but avoid running at
            // 60 FPS when nothing is moving or the window is unfocused.
            let frame = match (ui.input(|i| i.focused), moving || settling) {
                (true, true) => 16,
                (false, false) => 50,
                _ => 33,
            };
            ui.ctx().request_repaint_after(Duration::from_millis(frame));
        }
    }
}
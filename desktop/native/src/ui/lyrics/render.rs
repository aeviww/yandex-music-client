use super::*;

pub(super) fn ease(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    if t <= 0. || t >= 1. {
        return t;
    }
    let curve = |p: f32, a: f32, b: f32| {
        3. * (1. - p).powi(2) * p * a + 3. * (1. - p) * p * p * b + p.powi(3)
    };
    let (mut lo, mut hi) = (0., 1.);
    for _ in 0..12 {
        let mid = (lo + hi) * 0.5;
        if curve(mid, x1, x2) < t {
            lo = mid
        } else {
            hi = mid
        }
    }
    curve((lo + hi) * 0.5, y1, y2)
}
pub(super) fn draw_line(
    ui: &mut Ui,
    style: &LyricsStyle,
    text: &str,
    size: f32,
    distance: usize,
    progress: f32,
    accent: Color32,
    synced: bool,
    motion: bool,
) -> Response {
    let on = distance == 0;
    let karaoke = style.highlight == 2;
    let effect = if karaoke { style.line_effect } else { 3 };
    let duration = match effect {
        0 => 0.54,
        1 => 0.38,
        2 => 0.36,
        _ => 0.42,
    };
    let strength = ui.ctx().animate_bool_with_time(
        ui.next_auto_id().with("active"),
        on,
        if motion { duration } else { 0. },
    );
    let t = match effect {
        0 => ease(strength, 0.22, 1.45, 0.36, 1.),
        2 => ease(strength, 0.42, 0., 0.58, 1.),
        _ => ease(strength, 0., 0., 0.58, 1.),
    };
    let scale = 1.; // Stable glyph metrics and row height during transitions.
    let align = match style.align {
        1 => Align::Center,
        2 => Align::Max,
        _ => Align::Min,
    };
    let family = match style.face {
        1 => FontFamily::Name("serif".into()),
        2 => FontFamily::Name("jetbrains".into()),
        3 => FontFamily::Name("custom".into()),
        _ => font(size, style.weight >= 600.).family,
    };
    let width = ui.available_width();
    let layout = |scale: f32| {
        let mut job = egui::text::LayoutJob::simple(
            text.to_owned(),
            FontId::new(size * scale, family.clone()),
            ink(),
            width * scale,
        );
        job.halign = align;
        let fmt = &mut job.sections[0].format;
        fmt.line_height = Some(size * scale * style.height * if synced { 1. } else { 1.32 });
        fmt.extra_letter_spacing = -0.03 * size * scale;
        ui.painter().layout_job(job)
    };
    let galley = layout(scale);
    let h = galley.size().y / scale + if synced { size * 0.58 } else { 0. };
    let (rect, r) = ui.allocate_exact_size(
        vec2(width.max(1.), h.max(1.)),
        if synced {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if !ui.is_rect_visible(rect) {
        return r;
    }
    let shift = if motion && effect == 1 {
        8. * (1. - t)
    } else {
        0.
    };
    let x = match align {
        Align::Center => rect.center().x,
        Align::Max => rect.right(),
        _ => rect.left(),
    };
    let at = pos2(x + shift, rect.center().y - galley.size().y / 2.);
    let focus = r.hovered() || r.has_focus();
    let near = ui.ctx().animate_bool_with_time(
        r.id.with("near"),
        distance == 1,
        if motion { 0.35 } else { 0. },
    );
    let alpha = if !synced {
        0.88
    } else if focus {
        1.
    } else {
        (style.inactive / 100. + 0.18 * near) * if effect == 2 && motion { 0.75 } else { 1. }
    };
    let mut color = blend(
        ink().gamma_multiply(alpha),
        if style.highlight == 1 { accent } else { ink() },
        t.clamp(0., 1.),
    );
    let clip = ui.clip_rect();
    if synced {
        let v = (rect.center().y - clip.top()) / clip.height();
        color = color.gamma_multiply((v / 0.12).min((1. - v) / 0.14).clamp(0., 1.));
    }
    let paint = |p: &Painter, delta: Vec2, c| {
        p.galley_with_override_text_color(at + delta, galley.clone(), c)
    };
    let blur = if synced && distance > 1 && !focus {
        style.line_blur
    } else {
        0.
    };
    if blur > 0. || (style.glow && on) {
        let radius = if blur > 0. { blur } else { 8. };
        for k in 0..16 {
            let angle = k as f32 * 2.4;
            paint(
                ui.painter(),
                Vec2::angled(angle) * radius * (k as f32 / 12.).sqrt(),
                color.gamma_multiply(if blur > 0. { 0.0625 } else { 0.015 }),
            );
        }
        if blur > 0. {
            return r;
        }
    }
    if karaoke && on && style.words {
        let words = text.split_whitespace().count().max(1);
        let mut index = 0;
        for row in &galley.rows {
            for run in row
                .glyphs
                .split(|g| g.chr.is_whitespace())
                .filter(|g| !g.is_empty())
            {
                let phase = (progress * words as f32 - index as f32).clamp(0., 1.);
                let dy = if !motion {
                    0.
                } else if style.word_effect == 0 {
                    (1. - phase).powi(3) * size * 0.13
                } else {
                    -(phase * std::f32::consts::PI).sin() * size * 0.12
                };
                let last = run.last().unwrap();
                let region = Rect::from_min_max(
                    pos2(run[0].pos.x - 1., row.rect.top()),
                    pos2(last.pos.x + last.advance_width + 1., row.rect.bottom()),
                )
                .translate(at.to_vec2() + vec2(0., dy));
                paint(
                    &ui.painter().with_clip_rect(region),
                    vec2(0., dy),
                    color.gamma_multiply(0.44 + 0.56 * phase),
                );
                index += 1;
            }
        }
    } else {
        paint(ui.painter(), Vec2::ZERO, color);
        let base = if style.weight >= 600. { 700. } else { 400. };
        if style.weight > base {
            paint(
                ui.painter(),
                vec2((style.weight - base) * size / 6000., 0.),
                color,
            );
        }
    }
    if synced {
        r.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        r
    }
}

use super::*;

// An original landscape for the sample track, tinted with the current accent.
pub(super) fn cover(ui: &Ui, r: Rect, a: Color32) {
    let paint = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    let at = |x: f32, y: f32| pos2(r.left() + x * r.width(), r.top() + y * r.height());
    let night = Color32::from_rgb(19, 15, 51);
    let rose = blend(a, Color32::from_rgb(253, 82, 137), 0.38);
    let gold = Color32::from_rgb(255, 195, 132);
    let mut sky = egui::Mesh::default();
    for i in 0..=48 {
        let t = i as f32 / 48.;
        let c = if t < 0.44 {
            blend(night, rose, (t / 0.44).powf(1.6))
        } else {
            blend(rose, gold, ((t - 0.44) * 4.8).min(1.))
        };
        sky.colored_vertex(at(0., t), c);
        sky.colored_vertex(at(1., t), c);
        if i > 0 {
            let k = i * 2;
            sky.add_triangle(k - 2, k - 1, k);
            sky.add_triangle(k - 1, k, k + 1);
        }
    }
    paint.add(sky);
    for i in 1..96 {
        let x = (i * 173 % 257) as f32 / 257.;
        let y = (i * i * 31 % 241) as f32 / 660.;
        paint.circle_filled(
            at(x, y),
            if i % 9 == 0 { 1. } else { 0.55 },
            Color32::from_white_alpha(175),
        );
    }
    paint.circle_filled(
        at(0.61, 0.49),
        r.width() * 0.176,
        Color32::from_rgb(255, 232, 181),
    );
    for n in 0..7 {
        let f = n as f32;
        let c = blend(
            blend(rose, night, 0.24),
            Color32::from_rgb(10, 9, 24),
            f / 6.,
        );
        let ridge = |x: f32| {
            let u = x * 9. + f * 2.7;
            0.53 + f * 0.069
                + u.sin() * 0.066
                + (u * 2.4).cos() * 0.019
                + (u * 7.7).sin() * 0.006
                + (u * 17.).cos() * 0.004
        };
        let mut mesh = egui::Mesh::default();
        for j in 0..=200 {
            let x = j as f32 / 200.;
            let x = x * 1.012 - 0.006;
            mesh.colored_vertex(at(x, ridge(x)), c);
            mesh.colored_vertex(at(x, 1.01), c);
            if j > 0 {
                let k = j * 2;
                mesh.add_triangle(k - 2, k - 1, k);
                mesh.add_triangle(k - 1, k, k + 1);
            }
        }
        paint.add(mesh);
    }
}
pub(super) fn show(
    ui: &mut Ui,
    p: &Prefs,
    state: &mut Studio,
    spectrum: &[f32; 32],
    muted: bool,
    height: f32,
) {
    let a = rgb(p.accent);
    let button = state.button(ui.ctx(), p);
    let volume_marker = state.asset(ui.ctx(), p, "volume");
    let marker = state.asset(ui.ctx(), p, "progress");
    let fallback;
    let d = if p.theme == "custom" {
        &p.local_style.design
    } else if let Some(d) = state.preset.as_ref() {
        d
    } else {
        fallback = Design::default();
        &fallback
    };
    let player = &d.layout.player;
    let visible = |key: &str| player.items.iter().any(|i| !i.hidden && i.key == key);
    let fg = player.panel.text.map(rgb).unwrap_or_else(ink);
    let dim = player.panel.ink();
    let w = ui.available_width();
    let h = (height - 20.).clamp(300., 644.);
    let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let painter = ui.painter().clone();
    let bg = d.player.map(rgb).unwrap_or_else(surface);
    painter.rect_filled(r, 22., bg);
    for i in 0..90 {
        let t = i as f32 / 90.;
        let y = r.top() + 20. + t * (h - 200.);
        painter.rect_filled(
            Rect::from_min_size(pos2(r.left(), y), vec2(w, (h - 200.) / 90. + 1.)),
            0.,
            blend(bg, a, 0.15 * (1. - t)),
        );
    }
    painter.rect_filled(
        Rect::from_min_size(r.min, vec2(w, 42.)),
        egui::CornerRadius {
            nw: 22,
            ne: 22,
            sw: 0,
            se: 0,
        },
        blend(bg, a, 0.15),
    );
    if p.theme == "custom" {
        if let Some(c) = &mut state.clips.background {
            c.background(ui, r, d.wallpaper_opacity, p.motion);
        }
    }
    let text = |pt: Pos2, s: &str, size, heavy, color| {
        painter.text(pt, Align2::CENTER_CENTER, s, font(size, heavy), color);
    };
    let x = r.center().x;
    let y = r.bottom();
    let size = (h - 282.).min(w - 68.).max(60.);
    let art = Rect::from_center_size(pos2(x, r.top() + 50. + size / 2.), Vec2::splat(size));
    if visible("cover") {
        cover(ui, art, a);
        let radius = (d.corners.covers as f32).min(size * 0.5);
        // Mask the four corners without requiring an extra texture.
        for (corner, sx, sy) in [
            (art.left_top(), 1., 1.),
            (art.right_top(), -1., 1.),
            (art.left_bottom(), 1., -1.),
            (art.right_bottom(), -1., -1.),
        ] {
            if radius > 0. {
                let mut mask = egui::Mesh::default();
                let color = blend(
                    bg,
                    a,
                    0.15 * (1. - ((corner.y - r.top() - 20.) / (h - 200.)).clamp(0., 1.)),
                );
                mask.colored_vertex(corner, color);
                for i in 0..=16 {
                    let t = std::f32::consts::FRAC_PI_2 * i as f32 / 16.;
                    mask.colored_vertex(
                        corner + vec2(sx * (1. - t.sin()), sy * (1. - t.cos())) * radius,
                        color,
                    );
                    if i > 0 {
                        mask.add_triangle(0, i, i + 1);
                    }
                }
                painter.add(mask);
            }
        }
    }
    let center = if player.top { y - 98. } else { y - 123. };
    let timeline = if player.top { y - 143. } else { y - 81. };
    if visible("title") {
        text(pos2(x, y - 194.), "За горизонтом", 20., true, fg);
        text(pos2(x, y - 170.), "Север", 14., false, dim);
    }
    let bar = Rect::from_center_size(pos2(x, timeline), vec2(w - 140., 18.));
    let rail = Rail {
        style: d.into(),
        spectrum,
        marker,
    };
    rail.paint(ui, bar, 0.42, a);
    text(
        pos2(r.left() + 37., timeline),
        "1:24",
        12.,
        false,
        ink_dim(),
    );
    text(
        pos2(r.right() - 37., timeline),
        "3:20",
        12.,
        false,
        ink_dim(),
    );
    let controls = || {
        player
            .items
            .iter()
            .filter(|item| !item.hidden)
            .filter_map(|item| {
                Some(match item.key.as_str() {
                    "prev" => SKIP_BACK_FILL,
                    "next" => SKIP_FORWARD_FILL,
                    "play" => PLAY_FILL,
                    "shuffle" => SHUFFLE,
                    "repeat" => REPEAT,
                    "like" => HEART,
                    "dislike" => THUMBS_DOWN,
                    "mini" => PICTURE_IN_PICTURE,
                    "queue" => QUEUE,
                    "lyrics" => MICROPHONE_STAGE,
                    "quality" => WAVEFORM,
                    _ => return None,
                })
            })
    };
    let count = controls().count().max(1) as f32;
    let step = ((w - 54.) / count).min(46.);
    let mut cursor = x - (step * count + if visible("play") { 20. } else { 0. }) / 2.;
    for icon in controls() {
        if icon == PLAY_FILL {
            let b =
                Rect::from_center_size(pos2(cursor + step / 2. + 10., center), Vec2::splat(38.));
            if let Some(id) = button {
                Image::new((id, b.size()))
                    .corner_radius(corners().play)
                    .paint_at(ui, b);
                if d.show_play_icon {
                    paint_glyph(ui, b, PLAY_FILL);
                }
            } else {
                painter.rect_filled(b, corners().play, a);
                text(b.center(), PLAY_FILL, 17., false, accent_text(a));
            }
            cursor += 20.;
        } else {
            text(
                pos2(cursor + step / 2., center),
                icon,
                step.min(18.),
                false,
                dim,
            );
        }
        cursor += step;
    }
    let v = &player.volume;
    let mode = p.volume_display(v);
    let focus = p.theme == "custom"
        && ((state.tab == 3 && state.panel == Some(arrange::Target::Volume))
            || (state.tab == 1 && state.asset_focus == Some(actions::Slot::Volume)));
    let mut value = layout::Volume::level(muted, p.volume);
    if focus {
        value = state.sample_level.unwrap_or(value);
        let tray = Rect::from_center_size(pos2(x, y - 36.), vec2((w - 24.).min(320.), 48.));
        painter.rect_filled(tray, 15., blend(bg, a, 0.12));
        painter.rect_stroke(
            tray,
            15.,
            Stroke::new(1_f32, blend(bg, a, 0.5)),
            StrokeKind::Inside,
        );
    }
    let width = if visible("volume") && mode != VolumeDisplay::Percent {
        (v.width as f32).min((w - 118.).max(40.))
    } else {
        0.
    };
    let percent = visible("volume") && mode != VolumeDisplay::Slider;
    let mut left =
        x - (width + if visible("mute") { 30. } else { 0. } + if percent { 52. } else { 0. }) / 2.;
    for item in player.items.iter().filter(|i| !i.hidden) {
        match item.key.as_str() {
            "mute" => {
                text(
                    pos2(left + 13., y - 36.),
                    if value == 0. {
                        SPEAKER_SLASH
                    } else {
                        SPEAKER_HIGH
                    },
                    17.,
                    false,
                    dim,
                );
                left += 30.;
            }
            "volume" => {
                if width > 0. {
                    let rail =
                        Rect::from_center_size(pos2(left + width / 2., y - 36.), vec2(width, 20.));
                    if focus {
                        let response = ui
                            .interact(rail, ui.id().with("sample-level"), Sense::click_and_drag())
                            .on_hover_cursor(CursorIcon::PointingHand);
                        if let Some(pt) = response.interact_pointer_pos() {
                            value = ((pt.x - rail.left()) / width).clamp(0., 1.);
                            state.sample_level = Some(value);
                        }
                    }
                    v.rail(spectrum, volume_marker).paint(ui, rail, value, a);
                    left += width;
                }
                if percent {
                    text(
                        pos2(left + 26., y - 36.),
                        &format!("{:.0}%", value * 100.),
                        14.,
                        true,
                        fg,
                    );
                    left += 52.;
                }
            }
            _ => {}
        }
    }
    if state.busy || !state.message.is_empty() {
        let status = Rect::from_min_size(r.min + vec2(12., 10.), vec2(w - 68., 34.));
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(status)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                if state.busy {
                    ui.spinner();
                } else {
                    let msg = &state.message;
                    let width = (ui.available_width() - 42.).max(40.);
                    ui.add_sized(
                        vec2(width, 30.),
                        Label::new(RichText::new(msg).font(font(13., true)).color(ink()))
                            .truncate(),
                    )
                    .on_hover_text(msg);
                    if icon(ui, X, "Закрыть сообщение", ink_dim()) {
                        state.message.clear();
                    }
                }
            },
        );
    }
    expand(ui, r);
}
pub(super) fn expand(ui: &mut Ui, r: Rect) {
    let painter = ui.painter();
    let expand = Rect::from_min_size(r.right_top() + vec2(-47., 12.), Vec2::splat(34.));
    let res = ui
        .interact(expand, ui.id().with("expand"), Sense::click())
        .on_hover_text("Посмотреть в приложении");
    painter.circle_filled(
        expand.center(),
        17.,
        if res.hovered() { raised() } else { surface() },
    );
    painter.text(
        expand.center(),
        Align2::CENTER_CENTER,
        ARROWS_OUT_SIMPLE,
        font(18., false),
        ink(),
    );
    if res.clicked() {
        ui.ctx()
            .data_mut(|d| d.insert_temp(Id::new("studio-live-preview"), true));
    }
}

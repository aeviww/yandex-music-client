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
pub(in crate::ui) struct PlaybackSample {
    pub title: String,
    pub artists: String,
    pub position: i64,
    pub duration: i64,
    pub cover: Option<TextureId>,
    muted: bool,
    playing: bool,
}

impl PlaybackSample {
    pub fn progress(&self) -> f32 {
        if self.duration > 0 {
            (self.position as f32 / self.duration as f32).clamp(0., 1.)
        } else {
            0.
        }
    }
}

impl App {
    pub(in crate::ui) fn theme_playback_sample(&mut self) -> PlaybackSample {
        let saved = self.prefs.sessions.get(&self.uid);
        let playback = self.current().map(|track| (track, self.pos())).or_else(|| {
            let session = saved?;
            session.queue.get(session.index).map(|track| (track, session.progress))
        });

        let (title, artists, position, duration, url) = if let Some((track, position)) = playback {
            let duration = track.duration_ms.unwrap_or_default().max(0);
            let position = position.clamp(0, track.duration_ms.unwrap_or(i64::MAX).max(0));
            (track.title.clone(), artist(track), position, duration, track.cover_url.clone())
        } else {
            ("За горизонтом".into(), "Север".into(), 84_000, 200_000, None)
        };

        PlaybackSample {
            title,
            artists,
            position,
            duration,
            cover: url.as_deref().and_then(|url| self.art(url)),
            muted: self.player.muted,
            playing: self.playing(),
        }
    }
}

pub(super) fn show(
    ui: &mut Ui,
    p: &Prefs,
    state: &mut Studio,
    spectrum: &[f32; 32],
    sample: &PlaybackSample,
) {
    use layout::VolumeDisplay;

    let a = rgb(p.accent);
    let button = state.button(ui.ctx(), p);
    let volume_marker = state.asset(ui.ctx(), p, "volume");
    let marker = state.asset(ui.ctx(), p, "progress");
    let fallback = Design::default();
    let design = state.design(p).unwrap_or(&fallback);
    let mut player = design.layout.player.clone();
    player.volume.set_mode(p.volume_display(&player.volume));
    let bg = design.player;
    let show_play_icon = design.show_play_icon;
    let cover_radius = design.corners.covers;
    let seek = Rail {
        style: design.into(),
        spectrum,
        marker,
    };
    let rows: Vec<_> = player.items.iter().filter(|item| !item.hidden).collect();
    let title_size = rows
        .iter()
        .find(|item| item.key == "title")
        .map_or(0., |item| player.panel.face(item).size);
    let mut row_height = (title_size * 2.7).max(40.);
    if rows.iter().any(|item| item.key == "cover") {
        row_height = row_height.max(f32::from(player.cover));
    }

    let w = ui.available_width();
    let height = (row_height + 36.).max(p.player_height) + 2. * f32::from(player.panel.inset);
    let (bounds, _) = ui.allocate_exact_size(vec2(w, height), Sense::hover());
    let mut strip = ui.new_child(UiBuilder::new().id_salt("sample-strip").max_rect(bounds));
    strip.set_clip_rect(bounds.intersect(ui.clip_rect()));
    let bounds = state.backdrop(&strip, p, &player.panel, bg);
    let r = bounds.shrink2(vec2(20., 6.));
    let layout = super::super::player_bar::strip_layout(&player, rows, r, row_height);
    let paint = strip.painter().clone();
    let dim = player.panel.ink();
    let rail = layout.rail;
    let mut timeline = strip.new_child(UiBuilder::new().id_salt("sample-timeline").max_rect(rail));
    let rail = player.timeline.hover(&mut timeline, rail, p.motion);
    seek.paint(&timeline, rail, sample.progress(), a);
    if let Some(times) = layout.times {
        for (at, time) in times.into_iter().zip([sample.position, sample.duration]) {
            paint.text(at, Align2::CENTER_CENTER, clock(time), font(11., false), dim);
        }
    }

    let volume = &player.volume;
    let level = layout::Volume::level(sample.muted, p.volume);
    let volume_id = strip.id().with("level");
    let mut demo = strip.data(|data| data.get_temp::<f32>(volume_id));
    for (item, rect) in layout.items {
        let mut slot = strip.new_child(UiBuilder::new().id_salt(&item.key).max_rect(rect));
        let rect = item.motion.hover(&mut slot, rect, p.motion);
        let centered = |glyph, size| {
            paint.text(
                rect.center(),
                Align2::CENTER_CENTER,
                glyph,
                font(size, false),
                dim,
            );
        };
        match item.key.as_str() {
            "cover" => {
                let art = Rect::from_center_size(
                    rect.center(),
                    vec2(f32::from(player.cover_width), f32::from(player.cover)),
                );
                if let Some(texture) = sample.cover {
                    let uv = Rect::from_center_size(
                        pos2(0.5, 0.5),
                        vec2(
                            art.aspect_ratio().min(1.),
                            (1. / art.aspect_ratio()).min(1.),
                        ),
                    );
                    Image::new((texture, art.size()))
                        .uv(uv)
                        .corner_radius(cover_radius)
                        .paint_at(&slot, art);
                } else {
                    cover(&slot, art, a);
                }
            }
            "title" => {
                let face = player.panel.face(item);
                let mut top = rect.center().y - face.size;
                let paint = paint.with_clip_rect(rect.intersect(strip.clip_rect()));
                for (line, size, color) in [
                    (
                        sample.title.as_str(),
                        face.size,
                        player.panel.text.map(rgb).unwrap_or_else(ink),
                    ),
                    (sample.artists.as_str(), (face.size - 1.).max(10.), dim),
                ] {
                    let mut job = egui::text::LayoutJob::simple_singleline(
                        line.to_owned(),
                        FontId::new(size, face.family.clone()),
                        color,
                    );
                    job.wrap.max_width = rect.width();
                    job.wrap.max_rows = 1;
                    paint.galley(pos2(rect.left(), top), paint.layout_job(job), color);
                    top += face.size + 1.;
                }
            }
            "play" => {
                let button_rect = Rect::from_center_size(rect.center(), Vec2::splat(38.));
                let glyph = if sample.playing {
                    PAUSE_FILL
                } else {
                    PLAY_FILL
                };
                if let Some(texture) = button {
                    Image::new((texture, button_rect.size()))
                        .corner_radius(corners().play)
                        .paint_at(&slot, button_rect);
                    if show_play_icon {
                        paint_glyph(&slot, button_rect, glyph);
                    }
                } else {
                    paint.rect_filled(button_rect, corners().play, a);
                    paint.text(
                        button_rect.center(),
                        Align2::CENTER_CENTER,
                        glyph,
                        font(17., false),
                        accent_text(a),
                    );
                }
            }
            "volume" => {
                let mut value = demo.unwrap_or(level);
                let mut left = rect.left();
                if volume.mode() != VolumeDisplay::Percent {
                    let width = f32::from(volume.width);
                    let bar = Rect::from_min_size(
                        pos2(left + 10., rect.center().y - 8.),
                        vec2(width, 16.),
                    );
                    let response = slot
                        .interact(bar, volume_id, Sense::click_and_drag())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    if let Some(pt) = response.interact_pointer_pos() {
                        value = ((pt.x - bar.left()) / width).clamp(0., 1.);
                        demo = Some(value);
                        slot.data_mut(|data| data.insert_temp(volume_id, value));
                    }
                    volume
                        .rail(spectrum, volume_marker)
                        .paint(&slot, bar, value, a);
                    left += width + 10.;
                }
                if volume.mode() != VolumeDisplay::Slider {
                    let badge =
                        Rect::from_center_size(pos2(left + 26., rect.center().y), vec2(50., 26.));
                    paint.rect_filled(badge, 8., surface());
                    paint.rect_stroke(badge, 8., Stroke::new(1_f32, divider()), StrokeKind::Inside);
                    paint.text(
                        badge.center(),
                        Align2::CENTER_CENTER,
                        format!("{:.0}%", demo.unwrap_or(p.volume) * 100.),
                        font(13., true),
                        ink(),
                    );
                }
            }
            key => {
                let glyph = match key {
                    "prev" => SKIP_BACK_FILL,
                    "next" => SKIP_FORWARD_FILL,
                    "shuffle" => SHUFFLE,
                    "repeat" => REPEAT,
                    "like" => HEART,
                    "dislike" => THUMBS_DOWN,
                    "mini" => PICTURE_IN_PICTURE,
                    "queue" => QUEUE,
                    "lyrics" => MICROPHONE_STAGE,
                    "quality" => WAVEFORM,
                    "mute" if demo.unwrap_or(level) == 0. => SPEAKER_SLASH,
                    "mute" => SPEAKER_HIGH,
                    _ => continue,
                };
                centered(glyph, 17.);
            }
        }
    }

    let (tools, _) = ui.allocate_exact_size(vec2(w, 46.), Sense::hover());
    expand(ui, tools);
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

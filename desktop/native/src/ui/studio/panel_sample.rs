use super::{
    arrange::Target,
    layout::{Item, Mode, Panel},
    *,
};

/// These rows share the shell's labels, glyphs and motion, but never navigate or sign out.
fn rows(
    ui: &mut Ui,
    p: &Prefs,
    items: &[Item],
    panel: &Panel,
    metrics: (u8, u8, u8),
    expanded: bool,
) {
    let (size, height, radius) = metrics;
    let visible = items.iter().filter(|item| !item.hidden);
    ui.spacing_mut().item_spacing.y = 4.;
    for item in visible {
        let Some((_, icon, title)) = super::super::shell::route_info(item) else {
            continue;
        };
        let (r, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), height as f32), Sense::hover());
        let mut child = ui.new_child(UiBuilder::new().id_salt(&item.key).max_rect(r));
        let r = item.motion.hover(&mut child, r, p.motion);
        let active = item.key == "home";
        let a = rgb(p.accent);
        let paint = child.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        if active || response.hovered() {
            paint.rect_filled(
                r,
                radius,
                if active {
                    a.gamma_multiply(0.16)
                } else {
                    surface_hover()
                },
            );
        }
        let c = if expanded {
            r.left_center() + vec2(22., 0.)
        } else {
            r.center()
        };
        paint.text(
            c,
            Align2::CENTER_CENTER,
            icon,
            font(size as f32, false),
            if active { a } else { panel.ink() },
        );
        if expanded {
            paint.text(
                c + vec2(20., 0.),
                Align2::LEFT_CENTER,
                title,
                panel.face(item),
                if active { ink() } else { panel.ink() },
            );
        } else {
            response.on_hover_text(title);
        }
    }
}

pub(super) fn show(
    ui: &mut Ui,
    p: &Prefs,
    state: &mut Studio,
    target: Target,
    logo: TextureId,
    height: f32,
) {
    let (r, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), (height - 20.).clamp(300., 644.)),
        Sense::hover(),
    );
    let a = rgb(p.accent);
    ui.painter().rect_filled(r, 22., blend(surface(), a, 0.065));
    ui.painter().text(
        r.left_top() + vec2(20., 29.),
        Align2::LEFT_CENTER,
        target.title(),
        font(16., true),
        ink(),
    );
    super::sample::expand(ui, r);
    let bounds = Rect::from_min_max(r.min + vec2(12., 60.), r.max - vec2(12., 14.));
    let design = &p.local_style.design;
    let mut scene = ui.new_child(UiBuilder::new().max_rect(bounds).id_salt(target));
    scene.set_clip_rect(bounds.intersect(ui.clip_rect()));
    state.wallpaper(&scene, p);
    if target == Target::Sidebar {
        let s = &design.layout.sidebar;
        let gap = s.panel.inset as f32;
        let compact = 60. + 2. * gap;
        let full = if s.width == 0 {
            p.width
        } else {
            s.width as f32
        };
        let expanded =
            s.mode == Mode::Full || s.mode == Mode::Hover && scene.rect_contains_pointer(bounds);
        let motion = if expanded { &s.expand } else { &s.collapse };
        let t = motion.transition(
            ui.ctx(),
            scene.id().with("width"),
            expanded,
            p.motion && s.mode == Mode::Hover,
        );
        let w = egui::lerp(compact..=full, t).min(bounds.width());
        let rect = Rect::from_center_size(bounds.center(), vec2(w, bounds.height()));
        let mut panel = scene.new_child(UiBuilder::new().max_rect(rect));
        let inner = state
            .backdrop(&panel, p, &s.panel, design.sidebar)
            .shrink2(vec2(7., 8.));
        let mut body = panel.new_child(UiBuilder::new().max_rect(inner));
        body.set_clip_rect(inner.intersect(ui.clip_rect()));
        let wide = w >= 162.;
        if s.logo || s.gear {
            let (top, _) = body.allocate_exact_size(vec2(inner.width(), 48.), Sense::hover());
            if s.logo {
                let size = s.logo_size as f32;
                let id = state.asset(ui.ctx(), p, "logo").unwrap_or(logo);
                let c = if wide {
                    top.left_center() + vec2(8. + size / 2., 0.)
                } else {
                    top.center()
                };
                Image::new((id, Vec2::splat(size)))
                    .paint_at(&body, Rect::from_center_size(c, Vec2::splat(size)));
                if wide {
                    let mut face = s.panel.face(&s.brand);
                    if s.brand.size == 0 {
                        face.size += 5.;
                    }
                    let mut clip = top;
                    if s.gear {
                        clip.max.x -= 34.;
                    }
                    body.painter()
                        .with_clip_rect(clip.intersect(body.clip_rect()))
                        .text(
                            c + vec2(size / 2. + 8., 0.),
                            Align2::LEFT_CENTER,
                            if s.brand.label.is_empty() {
                                "mashiro"
                            } else {
                                &s.brand.label
                            },
                            face,
                            s.panel.text.map(rgb).unwrap_or_else(ink),
                        );
                }
            }
            if s.gear {
                let c = if wide {
                    top.right_center() - vec2(17., 0.)
                } else if s.logo {
                    body.allocate_exact_size(vec2(inner.width(), 34.), Sense::hover())
                        .0
                        .center()
                } else {
                    top.center()
                };
                body.painter().text(
                    c,
                    Align2::CENTER_CENTER,
                    GEAR,
                    font(s.icon as f32, false),
                    s.panel.ink(),
                );
            }
        }
        ScrollArea::vertical()
            .auto_shrink([false, true])
            .show(&mut body, |ui| {
                rows(ui, p, &s.items, &s.panel, (s.icon, s.row, s.radius), wide)
            });
    } else {
        let h = &design.layout.header;
        let mut top = bounds;
        top.max.y = top.min.y + (h.height as f32 + 16.).max(52.) + 2. * h.panel.inset as f32;
        let header = scene.new_child(UiBuilder::new().max_rect(top));
        let bar = state
            .backdrop(&header, p, &h.panel, h.color)
            .shrink2(vec2(9., 0.));
        let profile_width = if h.login && bar.width() > 315. {
            96.
        } else {
            36.
        };
        let profile = Rect::from_center_size(
            bar.right_center() - vec2(profile_width / 2., 0.),
            vec2(profile_width, 34.),
        );
        let paint = scene.painter();
        paint.rect_filled(profile, h.profile_radius, raised());
        paint.with_clip_rect(profile).text(
            profile.center(),
            Align2::CENTER_CENTER,
            if !h.login {
                USER
            } else if profile_width < 40. {
                "М"
            } else {
                "Профиль"
            },
            h.panel.face(&h.profile),
            h.panel.ink(),
        );
        let space = (profile.left() - bar.left() - 12.).max(1.);
        let width = (h.width as f32)
            .min(space * h.width as f32 / 900. + (space * 0.36))
            .min(space);
        let x = bar.left() + (space - width) * h.position as f32 / 100.;
        let search = Rect::from_center_size(
            pos2(x + width / 2., bar.center().y),
            vec2(width, h.height as f32),
        );
        paint.rect_filled(search, h.radius, raised());
        let c = search.left_center() + vec2(18., 0.);
        if let Some(id) = state.asset(ui.ctx(), p, "search") {
            Image::new((id, Vec2::splat(18.)))
                .paint_at(&scene, Rect::from_center_size(c, Vec2::splat(18.)));
        } else {
            paint.text(
                c,
                Align2::CENTER_CENTER,
                MAGNIFYING_GLASS,
                font(16., false),
                h.panel.ink(),
            );
        }
        paint
            .with_clip_rect(search.shrink(5.).intersect(scene.clip_rect()))
            .text(
                c + vec2(16., 0.),
                Align2::LEFT_CENTER,
                &h.placeholder,
                h.panel.face(&h.search),
                h.panel.ink(),
            );
        // Keep the search bar in context against the active theme.
        let side = (bounds.width() - 42.)
            .min(bounds.height() - top.height() - 80.)
            .clamp(72., 240.);
        let art = Rect::from_center_size(
            pos2(bounds.center().x, bounds.bottom() - side / 2. - 58.),
            Vec2::splat(side),
        );
        super::sample::cover(&scene, art, a);
        paint.text(
            art.center_bottom() + vec2(0., 18.),
            Align2::CENTER_CENTER,
            "За горизонтом",
            font(17., true),
            ink(),
        );
        paint.text(
            art.center_bottom() + vec2(0., 39.),
            Align2::CENTER_CENTER,
            "Север",
            font(13., false),
            ink_dim(),
        );
        let width = bar.width().min(230.);
        let height = ((h.items.iter().filter(|i| !i.hidden).count() * 40 + 14) as f32)
            .min(bounds.bottom() - top.bottom() - 8.);
        let menu = Rect::from_min_size(
            pos2(profile.right() - width, top.bottom() + 8.),
            vec2(width, height),
        );
        paint.rect_filled(menu, design.corners.windows, raised());
        let mut body = scene.new_child(UiBuilder::new().max_rect(menu.shrink(7.)));
        ScrollArea::vertical()
            .auto_shrink([false, true])
            .show(&mut body, |ui| {
                rows(ui, p, &h.items, &h.panel, (17, 36, 8), true)
            });
    }
}

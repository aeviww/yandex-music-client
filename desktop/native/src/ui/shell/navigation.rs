use super::*;
use studio::layout::*;

/// How far the sidebar is open. `progress` runs evenly from 0 to 1, the parts follow it
/// in turn: the panel springs out, icons slide to their places, labels arrive one by one.
#[derive(Clone, Copy)]
struct Reveal {
    progress: f32,
    steps: bool,
}
impl Reveal {
    const TIME: f32 = 0.38;

    /// Fast start and a small overshoot that settles exactly at 1.
    fn spring(t: f32) -> f32 {
        let x = t.clamp(0., 1.) - 1.;
        1. + 2.1 * x * x * x + 1.1 * x * x
    }
    fn settle(t: f32) -> f32 {
        1. - (1. - t.clamp(0., 1.)).powi(3)
    }
    fn glide(self) -> f32 {
        Self::settle(self.progress / 0.7)
    }
    fn label(self, index: usize) -> f32 {
        if !self.steps {
            return self.progress;
        }
        let start = 0.12 + index.min(8) as f32 * 0.05;
        Self::settle((self.progress - start) / 0.48)
    }
}

impl App {
    pub(in crate::ui) fn sidebar(&mut self, ctx: &Context) {
        let color = self.prefs.design().sidebar;
        let s = self.prefs.design().layout.sidebar.clone();
        let gap = s.panel.inset as f32;
        let compact = 60. + 2. * gap;
        let full = (if s.width == 0 {
            self.prefs.width
        } else {
            s.width as f32
        })
        .clamp(170., (ctx.screen_rect().width() - 380.).max(170.));
        let id = Id::new("sidebar-expand");
        let last = ctx.data(|d| d.get_temp::<f32>(id)).unwrap_or(compact);
        let hovered = ctx
            .pointer_hover_pos()
            .is_some_and(|p| p.x <= last && p.y < ctx.available_rect().bottom());
        let wide = s.mode == Mode::Full || s.mode == Mode::Hover && hovered;
        let motion = if wide { &s.expand } else { &s.collapse };
        // «Сдвиг» is the standard effect. Other effects keep the look and the time set for them.
        let cascade = self.prefs.motion && motion.effect == Effect::Slide;
        let (reveal, t) = if s.mode == Mode::Icons {
            (Reveal { progress: 0., steps: false }, 0.)
        } else if cascade {
            let time = if motion.ms == Motion::default().ms {
                Reveal::TIME
            } else {
                motion.ms as f32 / 1000.
            };
            let progress = ctx.animate_value_with_time(id.with("cascade"), f32::from(u8::from(wide)), time);
            let t = if wide {
                Reveal::spring(progress)
            } else {
                progress * progress * (3. - 2. * progress)
            };
            (Reveal { progress, steps: true }, t)
        } else {
            let t = motion.transition(ctx, id.with("plain"), wide, self.prefs.motion);
            (Reveal { progress: t.clamp(0., 1.), steps: false }, t)
        };
        let width = egui::lerp(compact..=full, t);
        ctx.data_mut(|d| d.insert_temp(id, width));
        SidePanel::left("sidebar")
            .min_width(1.)
            .exact_width(width)
            .resizable(false)
            .show_separator_line(false)
            .frame(panel())
            .show(ctx, |ui| {
                let bounds = self
                    .studio
                    .backdrop(ui, &self.prefs, &s.panel, color)
                    .shrink2(vec2(7., 8.));
                let mut child = ui.new_child(UiBuilder::new().max_rect(bounds));
                let bounds = if self.prefs.motion && !cascade {
                    motion.apply(&mut child, bounds, 4. * t * (1. - t))
                } else {
                    bounds
                };
                let mut child = child.new_child(UiBuilder::new().max_rect(bounds));
                let ui = &mut child;
                ui.set_clip_rect(bounds);
                ui.spacing_mut().item_spacing.y = 4.;
                let glide = reveal.glide();
                let expanded = reveal.progress > 0.;
                let on = self.prefs.motion;
                let gear_size = if s.gear && expanded { 34. } else { 0. };
                // Where icons stand while the panel is closed.
                let compact_center = (compact - 2. * gap - 14.) / 2.;
                if s.logo || s.gear {
                    let (r, _) = ui.allocate_exact_size(vec2(bounds.width(), 48.), Sense::hover());
                    if s.logo {
                        let mut b = ui.new_child(UiBuilder::new().id_salt("brand").max_rect(r));
                        let r = s.brand.motion.hover(&mut b, r, on);
                        let logo = self
                            .studio
                            .asset(ctx, &self.prefs, "logo")
                            .unwrap_or(self.logo.id());
                        let size = s.logo_size as f32;
                        let c = pos2(
                            egui::lerp(r.left() + compact_center..=r.left() + 8. + size / 2., glide),
                            r.center().y,
                        );
                        Image::new((logo, Vec2::splat(size)))
                            .paint_at(&b, Rect::from_center_size(c, Vec2::splat(size)));
                        if expanded {
                            let mut face = s.panel.face(&s.brand);
                            if s.brand.size == 0 {
                                face.size += 5.;
                            }
                            let mut clip = r;
                            clip.max.x -= gear_size;
                            let name = reveal.label(0);
                            b.multiply_opacity(name);
                            b.painter().with_clip_rect(clip.intersect(ui.clip_rect())).text(
                                c + vec2(size / 2. + 8. - 14. * (1. - name), 0.),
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
                        // Closed, the gear stands under the logo. It travels to the corner on opening.
                        let below = if s.logo { 34. * (1. - glide) } else { 0. };
                        if below > 0. {
                            ui.allocate_exact_size(vec2(bounds.width(), below), Sense::hover());
                        }
                        let drop = if s.logo { 45. * (1. - glide) } else { 0. };
                        let r = Rect::from_center_size(
                            pos2(
                                egui::lerp(r.left() + compact_center..=r.right() - 17., glide),
                                r.center().y + drop,
                            ),
                            Vec2::splat(30.),
                        );
                        let mut b = ui.new_child(UiBuilder::new().id_salt("gear").max_rect(r));
                        let r = s.settings.hover(&mut b, r, on);
                        b.painter().text(
                            r.center(),
                            Align2::CENTER_CENTER,
                            GEAR,
                            font(s.icon as f32, false),
                            s.panel.ink(),
                        );
                        if b.interact(r, b.id(), Sense::click())
                            .on_hover_text("Настройки")
                            .clicked()
                        {
                            self.open(Page::Settings, "Настройки");
                        }
                    }
                }
                if self.uid != 0 {
                    ScrollArea::vertical()
                        .id_salt("routes")
                        .max_height(ui.available_height().max(40.))
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            for (i, item) in s.items.iter().filter(|a| !a.hidden).enumerate() {
                                self.route_button(
                                    ui,
                                    item,
                                    &s.panel,
                                    s.icon,
                                    s.row,
                                    s.radius,
                                    egui::lerp(compact_center..=22., glide),
                                    reveal.label(i + 1),
                                );
                            }
                        });
                }
                // Playlists come last. The closed panel shows covers only, they fade out before
                // the full list appears.
                let extra = Reveal::settle((reveal.progress - 0.45) / 0.55);
                if extra > 0. {
                    ui.multiply_opacity(extra);
                    ui.add_space(10. * (1. - extra));
                    self.sidebar_extra(ui, None);
                } else {
                    ui.multiply_opacity(1. - reveal.progress / 0.45);
                    self.sidebar_extra(ui, Some(compact_center));
                }
            });
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn route_button(
        &mut self,
        ui: &mut Ui,
        a: &Item,
        p: &Panel,
        icon_size: u8,
        height: u8,
        radius: u8,
        icon_x: f32,
        label: f32,
    ) -> bool {
        let Some((page, icon, title)) = route_info(a) else {
            return false;
        };
        let exit = a.key == "logout";
        let (r, res) =
            ui.allocate_exact_size(vec2(ui.available_width(), height as f32), Sense::click());
        let mut b = ui.new_child(UiBuilder::new().id_salt(&a.key).max_rect(r));
        let r = a.motion.hover(&mut b, r, self.prefs.motion);
        let active = !exit && (self.page == page
            || (page == Page::Search && matches!(self.page, Page::Mix(_))));
        if active || res.hovered() {
            b.painter().rect_filled(
                r,
                radius,
                if active {
                    self.accent().gamma_multiply(0.16)
                } else {
                    surface_hover()
                },
            );
        }
        let c = r.left_center() + vec2(icon_x, 0.);
        b.painter().text(
            c,
            Align2::CENTER_CENTER,
            icon,
            font(icon_size as f32, false),
            if active { self.accent() } else { p.ink() },
        );
        if label > 0. {
            b.multiply_opacity(label);
            b.painter()
                .with_clip_rect(r.intersect(ui.clip_rect()))
                .text(
                    c + vec2(20. - 16. * (1. - label), 0.),
                    Align2::LEFT_CENTER,
                    title,
                    p.face(a),
                    if active { ink() } else { p.ink() },
                );
        }
        if res
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(title)
            .clicked()
        {
            if exit {
                self.logout();
            } else {
                self.open(page, title);
            }
            return true;
        }
        false
    }
}

pub(in crate::ui) fn route_info(a: &Item) -> Option<(Page, &str, &str)> {
    let (page, icon) = match a.key.as_str() {
        "home" => (Page::Home, HOUSE),
        "search" => (Page::Search, MAGNIFYING_GLASS),
        "wave" => (Page::Wave, WAVE_SINE),
        "liked" => (Page::Liked, HEART),
        "collection" => (Page::Collection, BOOK_OPEN),
        "library" => (Page::Library, FUNNEL),
        "stats" => (Page::Stats, CHART_BAR),
        "settings" => (Page::Settings, GEAR),
        "logout" => (Page::Settings, SIGN_OUT),
        _ => return None,
    };
    let exit = a.key == "logout";
    let title = if a.label.is_empty() || exit {
        NAV.iter().chain(ACCOUNT).find(|v| v.0 == a.key)?.1
    } else {
        &a.label
    };
    Some((
        page,
        if a.glyph.is_empty() || exit {
            icon
        } else {
            &a.glyph
        },
        title,
    ))
}

#[test]
fn sidebar_parts_start_closed_and_settle_open() {
    for steps in [true, false] {
        let at = |progress| Reveal { progress, steps };
        for i in 0..12 {
            assert_eq!(at(0.).label(i), 0.);
            assert!((at(1.).label(i) - 1.).abs() < 1e-3, "{i}");
        }
        assert_eq!(at(0.).glide(), 0.);
        assert_eq!(at(1.).glide(), 1.);
    }
    let half = Reveal { progress: 0.4, steps: true };
    assert!(half.label(0) > half.label(3) && half.label(3) > half.label(7));
    assert!(Reveal::spring(0.).abs() < 1e-3 && (Reveal::spring(1.) - 1.).abs() < 1e-6);
    let peak = (0..=100).map(|i| Reveal::spring(i as f32 / 100.)).fold(0., f32::max);
    assert!(peak > 1. && peak < 1.06, "{peak}");
}

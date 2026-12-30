use super::*;
use studio::layout::*;

impl App {
    pub(in crate::ui) fn sidebar(&mut self, ctx: &Context) {
        let d = self.studio.design(&self.prefs);
        let color = d.and_then(|d| d.sidebar);
        let s = d.map(|d| d.layout.sidebar.clone()).unwrap_or_default();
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
        let t = motion.transition(ctx, id, wide, self.prefs.motion && s.mode == Mode::Hover);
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
                let bounds = if self.prefs.motion && s.mode == Mode::Hover {
                    motion.apply(&mut child, bounds, 4. * t * (1. - t))
                } else {
                    bounds
                };
                let mut child = child.new_child(UiBuilder::new().max_rect(bounds));
                let ui = &mut child;
                ui.set_clip_rect(bounds);
                ui.spacing_mut().item_spacing.y = 4.;
                let expanded = width >= 162.;
                let on = self.prefs.motion;
                let gear_size = if s.gear && expanded { 34. } else { 0. };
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
                        let c = if !expanded {
                            r.center()
                        } else {
                            r.left_center() + vec2(8. + size / 2., 0.)
                        };
                        Image::new((logo, Vec2::splat(size)))
                            .paint_at(&b, Rect::from_center_size(c, Vec2::splat(size)));
                        if expanded {
                            let mut face = s.panel.face(&s.brand);
                            if s.brand.size == 0 {
                                face.size += 5.;
                            }
                            let mut clip = r;
                            clip.max.x -= gear_size;
                            b.painter().with_clip_rect(clip).text(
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
                        let r = if expanded {
                            Rect::from_center_size(
                                r.right_center() - vec2(17., 0.),
                                Vec2::splat(30.),
                            )
                        } else if s.logo {
                            ui.allocate_exact_size(vec2(bounds.width(), 34.), Sense::hover())
                                .0
                        } else {
                            r
                        };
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
                            for item in s.items.iter().filter(|a| !a.hidden) {
                                self.route_button(
                                    ui, item, &s.panel, s.icon, s.row, s.radius, expanded,
                                );
                            }
                        });
                }
                if expanded {
                    self.sidebar_extra(ui);
                }
            });
    }
    pub(super) fn route_button(
        &mut self,
        ui: &mut Ui,
        a: &Item,
        p: &Panel,
        icon_size: u8,
        height: u8,
        radius: u8,
        expanded: bool,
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
        let c = if expanded {
            r.left_center() + vec2(22., 0.)
        } else {
            r.center()
        };
        b.painter().text(
            c,
            Align2::CENTER_CENTER,
            icon,
            font(icon_size as f32, false),
            if active { self.accent() } else { p.ink() },
        );
        if expanded {
            b.painter()
                .with_clip_rect(r.intersect(ui.clip_rect()))
                .text(
                    c + vec2(20., 0.),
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

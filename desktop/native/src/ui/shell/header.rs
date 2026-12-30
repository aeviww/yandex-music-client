use super::*;
use studio::layout::*;
impl App {
    pub(in crate::ui) fn header(&mut self, ctx: &Context) {
        let h = self
            .studio
            .design(&self.prefs)
            .map(|d| d.layout.header.clone())
            .unwrap_or_default();
        TopBottomPanel::top("header")
            .exact_height((h.height as f32 + 16.).max(52.) + 2. * h.panel.inset as f32)
            .show_separator_line(false)
            .frame(panel())
            .show(ctx, |ui| {
                let r = self
                    .studio
                    .backdrop(ui, &self.prefs, &h.panel, h.color)
                    .shrink2(vec2(10., 0.));
                let mut b = ui.new_child(
                    UiBuilder::new()
                        .max_rect(r)
                        .layout(Layout::right_to_left(Align::Center)),
                );
                b.spacing_mut().item_spacing.x = 2.;
                controls(&mut b);
                let on = self.prefs.motion;
                if self.uid == 0 {
                    if pill(&mut b, "Войти", false) {
                        self.logout();
                    }
                } else {
                    let w = if h.login && r.width() > 510. {
                        124.
                    } else {
                        36.
                    };
                    let (rect, res) = b.allocate_exact_size(vec2(w, 34.), Sense::click());
                    let mut profile =
                        b.new_child(UiBuilder::new().id_salt("profile").max_rect(rect));
                    let rect = h.profile.motion.hover(&mut profile, rect, on);
                    profile.painter().rect_filled(
                        rect,
                        h.profile_radius,
                        if res.hovered() {
                            surface_hover()
                        } else {
                            raised()
                        },
                    );
                    let name = self.account_display_name();
                    let text = if !h.login {
                        USER.into()
                    } else if w < 40. {
                        name.chars().take(1).collect::<String>().to_uppercase()
                    } else {
                        name.to_string()
                    };
                    profile.painter().with_clip_rect(rect.shrink(2.)).text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        text,
                        h.panel.face(&h.profile),
                        h.panel.ink(),
                    );
                    self.account_popup(ctx, &h, res);
                }
                let mut left = r.left() + 4.;
                if !self.back.is_empty() {
                    let rect =
                        Rect::from_center_size(pos2(left + 15., r.center().y), Vec2::splat(30.));
                    let mut back = ui.new_child(UiBuilder::new().id_salt("back").max_rect(rect));
                    let rect = h.back.hover(&mut back, rect, on);
                    if back
                        .put(
                            rect,
                            Button::new(
                                RichText::new(ARROW_LEFT)
                                    .font(font(17., false))
                                    .color(h.panel.ink()),
                            )
                            .frame(false),
                        )
                        .clicked()
                    {
                        if let Some((p, title, q)) = self.back.pop() {
                            self.query = q;
                            self.load(p, &title);
                        }
                    }
                    left += 38.;
                }
                let right = b.available_rect_before_wrap().right() - 10.;
                let available = (right - left).max(1.);
                let width = if self.uid != 0 && self.prefs.show_search {
                    (h.width as f32).min((available - 26.).max(1.))
                } else {
                    0.
                };
                let x = left + (available - width) * h.position as f32 / 100.;
                for (start, end) in [(left, x), (x + width, right)] {
                    if end - start > 1. {
                        let rect = Rect::from_min_max(pos2(start, r.top()), pos2(end, r.bottom()));
                        drag(
                            &mut ui.new_child(
                                UiBuilder::new()
                                    .max_rect(rect)
                                    .layout(Layout::left_to_right(Align::Center)),
                            ),
                            end - start,
                        );
                    }
                }
                if width < 54. {
                    return;
                }
                let rect = Rect::from_center_size(
                    pos2(x + width / 2., r.center().y),
                    vec2(width, h.height as f32),
                );
                let mut child = ui.new_child(UiBuilder::new().id_salt("query").max_rect(rect));
                let rect = h.search.motion.hover(&mut child, rect, on);
                child.painter().rect_filled(rect, h.radius, raised());
                let mut input = rect.shrink2(vec2(8., 0.));
                input.min.x += 26.;
                let res = child.put(
                    input,
                    TextEdit::singleline(&mut self.query)
                        .font(h.panel.face(&h.search))
                        .text_color(h.panel.ink())
                        .hint_text(&h.placeholder)
                        .frame(false)
                        .vertical_align(Align::Center)
                        .desired_width(input.width()),
                );
                let t = h
                    .typing
                    .pulse(ctx, res.id.with("typing"), res.changed(), on);
                let icon = h.typing.apply(
                    &mut child,
                    Rect::from_center_size(rect.left_center() + vec2(18., 0.), Vec2::splat(18.)),
                    t,
                );
                if let Some(id) = self.studio.asset(ctx, &self.prefs, "search") {
                    Image::new((id, icon.size())).paint_at(&child, icon);
                } else {
                    child.painter().text(
                        icon.center(),
                        Align2::CENTER_CENTER,
                        MAGNIFYING_GLASS,
                        font(16., false),
                        h.panel.ink(),
                    );
                }
                if res.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    self.view.by_line = false;
                    self.open(Page::Search, "Поиск");
                }
            });
    }
    fn account_popup(&mut self, ctx: &Context, h: &Header, res: Response) {
        let id = res.id.with("account");
        let mut open = ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
        if res.clicked() {
            open = !open;
        }
        let m = if open { &h.open } else { &h.close };
        let t = m.transition(ctx, id, open, self.prefs.motion);
        if t > 0. {
            let rect = Rect::from_min_size(
                res.rect.left_bottom() + vec2(res.rect.width() - 224., 6.),
                vec2(224., 1.),
            );
            let area = Area::new(id)
                .order(Order::Foreground)
                .fixed_pos(rect.min)
                .interactable(open)
                .show(ctx, |ui| {
                    ui.multiply_opacity(t);
                    let r = m.apply(ui, rect, 1. - t);
                    ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
                        egui::Frame::popup(ui.style())
                            .fill(surface())
                            .corner_radius(h.profile_radius)
                            .show(ui, |ui| {
                                ui.set_width(208.);
                                for item in h.items.iter().filter(|a| !a.hidden) {
                                    if self.route_button(
                                        ui,
                                        item,
                                        &h.panel,
                                        17,
                                        34,
                                        h.profile_radius,
                                        true,
                                    ) {
                                        open = false;
                                    }
                                }
                            });
                    });
                });
            if area.response.clicked_elsewhere() && !res.clicked()
                || ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
            {
                open = false;
            }
        }
        ctx.data_mut(|d| d.insert_temp(id, open));
    }
}

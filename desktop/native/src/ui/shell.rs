use super::*;

impl App {
    pub(crate) fn accent(&self) -> Color32 {
        let [r, g, b] = self.prefs.accent;
        Color32::from_rgb(r, g, b)
    }
    pub(super) fn cover(
        &mut self,
        ui: &mut Ui,
        url: Option<&str>,
        size: f32,
        round: bool,
    ) -> Response {
        let (rect, r) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
        if ui.is_rect_visible(rect) {
            let rect = if size == 142. {
                let t = ui.ctx().animate_bool_with_time(
                    r.id.with("zoom"),
                    r.hovered(),
                    if self.prefs.motion { 0.2 } else { 0. },
                );
                rect.expand(t * 1.8)
            } else {
                rect
            };
            let radius = if round {
                size / 2.
            } else {
                9f32.min(size / 4.)
            };
            if let Some(id) = url.and_then(|v| self.art(v)) {
                Image::new((id, rect.size()))
                    .corner_radius(radius)
                    .paint_at(ui, rect);
            } else {
                ui.painter().rect_filled(rect, radius, surface_hover());
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    MUSIC_NOTES_SIMPLE,
                    font(size * 0.4, false),
                    ink_dim(),
                );
            }
        }
        r
    }
    pub(super) fn welcome(&mut self, ctx: &Context) {
        CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::from_gray(9)))
            .show(ctx, |ui| self.welcome_content(ctx, ui));
    }
    fn welcome_content(&mut self, ctx: &Context, ui: &mut Ui) {
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), 42.),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.add_space(18.);
                ui.image((self.logo.id(), Vec2::splat(20.)));
                label(ui, "mashiro", 15., true, ink());
                drag(ui, ui.available_width() - 162.);
                ui.with_layout(Layout::right_to_left(Align::Center), controls);
            },
        );
        let width = ui.available_width().min(1120.) - 80.;
        let x = ui.available_width() / 2.;
        let y = ui.available_height() / 2.;
        ui.scope_builder(
            UiBuilder::new().max_rect(Rect::from_min_size(
                pos2(x - width / 2., y - 108.),
                vec2((width - 410.).max(1.), 260.),
            )),
            |ui| {
                ui.image((self.logo.id(), Vec2::splat(80.)));
                ui.add_space(20.);
                label(ui, "Привет,", 54., true, ink());
                ui.add_space(-12.);
                label(ui, "это mashiro.", 54., true, ink());
            },
        );
        ui.scope_builder(
            UiBuilder::new().max_rect(Rect::from_min_size(
                pos2(x + width / 2. - 400., y - 90.),
                vec2(400., 300.),
            )),
            |ui| {
                label(ui, "Войти в mashiro", 32., true, ink());
                ui.add_space(22.);
                if self.busy {
                    if self.code.is_empty() {
                        ui.spinner();
                    } else {
                        label(ui, "Введи код на oauth.yandex.ru/device", 15., false, ink_dim());
                        if btn(ui, &self.code, 400., 54., surface_hover(), ink(), 24.)
                            .on_hover_text("Скопировать код")
                            .clicked()
                        {
                            ctx.copy_text(self.code.clone())
                        }
                        if pill(ui, "Открыть Яндекс", false) {
                            let _ = webbrowser::open("https://oauth.yandex.ru/device");
                        }
                    }
                    if pill(ui, "Отмена", false) {
                        self.cancel()
                    }
                } else if self.manual {
                    let enter = field(ui, &mut self.token, "OAuth-токен", 400., true).lost_focus()
                        && ui.input(|i| i.key_pressed(Key::Enter));
                    if (btn(ui, "Войти", 400., 48., ink(), Color32::BLACK, 16.).clicked() || enter)
                        && !self.token.trim().is_empty()
                    {
                        let token = std::mem::take(&mut self.token);
                        self.authenticate(token, true)
                    }
                    if pill(ui, "Назад", false) {
                        self.manual = false;
                        self.token.clear();
                    }
                } else {
                    let sign_in = btn(ui, "", 400., 52., ink(), Color32::BLACK, 16.);
                    ui.painter().text(
                        sign_in.rect.left_center() + vec2(20., 0.),
                        Align2::LEFT_CENTER,
                        "Войти через Яндекс",
                        font(16., true),
                        Color32::BLACK,
                    );
                    ui.painter().text(
                        sign_in.rect.right_center() - vec2(20., 0.),
                        Align2::RIGHT_CENTER,
                        CARET_RIGHT,
                        font(20., true),
                        Color32::BLACK,
                    );
                    if sign_in.clicked() {
                        self.device()
                    }
                    ui.add_space(6.);
                    label(ui, "Для прослушивания нужен Яндекс Плюс.", 14., false, ink_dim());
                    ui.add_space(18.);
                    ui.horizontal(|ui| {
                        if pill(ui, "Войти с токеном", false) {
                            self.manual = true
                        }
                        if pill(ui, "Локальная музыка", false) {
                            self.offline()
                        }
                    });
                }
                if !self.error.is_empty() {
                    ui.colored_label(Color32::LIGHT_RED, &self.error);
                }
            },
        );
        ui.painter().text(
            pos2(x, ui.max_rect().bottom() - 30.),
            Align2::CENTER_CENTER,
            "mashiro — неофициальный клиент Я.Музыки. ООО «Яндекс» к проекту отношения не имеет.",
            font(12., false),
            ink_dim(),
        );
    }
    fn nav(
        &mut self,
        ui: &mut Ui,
        p: Page,
        ico: &str,
        title: &str,
        cover: Option<&str>,
        count: Option<i64>,
    ) {
        let (r, res) = ui.allocate_exact_size(
            vec2(
                ui.available_width(),
                if count.is_some() { 40. } else { 34. },
            ),
            Sense::click(),
        );
        if !ui.is_rect_visible(r) {
            return;
        }
        let active = self.page == p;
        let opacity = ui.ctx().animate_bool_with_time(
            res.id.with("nav"),
            active || res.hovered(),
            ui.style().animation_time,
        );
        if opacity > 0. {
            ui.painter().rect_filled(
                r,
                ART_RADIUS,
                (if active { surface_hover() } else { surface() }).gamma_multiply(opacity),
            );
        }
        let y = r.center().y;
        let mut play_hit = false;
        if let Some(n) = count {
            let area = Rect::from_center_size(pos2(r.left() + 27., y), Vec2::splat(30.));
            if let Some(id) = cover.and_then(|s| self.art(s)) {
                Image::new((id, area.size()))
                    .corner_radius(ART_RADIUS - 1)
                    .paint_at(ui, area)
            } else {
                ui.painter().rect_filled(area, 6., divider());
                ui.painter().text(
                    area.center(),
                    Align2::CENTER_CENTER,
                    PLAYLIST,
                    font(17., false),
                    ink_dim(),
                );
            }
            if matches!(p, Page::Playlist(..)) && opacity > 0. && res.hovered() {
                ui.painter()
                    .rect_filled(area, 6., Color32::from_black_alpha(145));
                ui.painter().text(
                    area.center(),
                    Align2::CENTER_CENTER,
                    PLAY_FILL,
                    font(16., false),
                    ink(),
                );
                play_hit = res
                    .interact_pointer_pos()
                    .is_some_and(|pt| area.contains(pt));
            }
            ui.painter().text(
                pos2(r.right() - 12., y),
                Align2::RIGHT_CENTER,
                n,
                font(11., false),
                ink_dim(),
            );
        } else {
            ui.painter().text(
                pos2(r.left() + 22., y),
                Align2::CENTER_CENTER,
                ico,
                font(17., false),
                if active { self.accent() } else { ink_dim() },
            );
        }
        let mut clip = r;
        clip.max.x -= if count.is_some() { 42. } else { 4. };
        ui.painter()
            .with_clip_rect(clip.intersect(ui.clip_rect()))
            .text(
                pos2(r.left() + if count.is_some() { 50. } else { 42. }, y),
                Align2::LEFT_CENTER,
                title,
                font(13., active),
                if active || count.is_some() {
                    ink()
                } else {
                    ink_dim()
                },
            );
        if let Page::Playlist(owner, kind) = p {
            let pin = super::pins::SidebarPin::playlist(owner, kind, title, cover);
            res.context_menu(|ui| self.sidebar_pin_menu(ui, pin));
        }
        if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            if let Page::Playlist(owner, kind) = p {
                if play_hit {
                    self.play_playlist(owner, kind);
                    return;
                }
            }
            self.open(p, title)
        }
    }
    pub(super) fn sidebar(&mut self, ctx: &Context) {
        SidePanel::left("sidebar")
            .exact_width(self.prefs.width)
            .resizable(false)
            .show_separator_line(false)
            .frame(panel().inner_margin(Margin::symmetric(8, 0)))
            .show(ctx, |ui| {
                let area = ui.max_rect();
                ui.painter().vline(
                    area.right() + 7.,
                    area.y_range(),
                    Stroke::new(1.0_f32, divider()),
                );
                ui.add_space(2.);
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), 48.),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.add_space(8.);
                        ui.image((self.logo.id(), Vec2::splat(20.)));
                        label(ui, "mashiro", 19., true, ink());
                        label(ui, "β", 11., false, ink_dim());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon(ui, GEAR, "Настройки", ink_dim()) {
                                self.open(Page::Settings, "Настройки")
                            }
                        });
                    },
                );
                ui.add_space(8.);
                ui.spacing_mut().item_spacing.y = 2.;
                for (p, i, t) in [
                    (Page::Home, HOUSE, "Главное"),
                    (Page::Search, MAGNIFYING_GLASS, "Поиск"),
                    (Page::Wave, WAVE_SINE, "Моя волна"),
                    (Page::Liked, HEART, "Мне нравится"),
                    (Page::Collection, BOOK_OPEN, "Коллекция"),
                    (Page::Library, FUNNEL, "Поиск в библиотеке"),
                    (Page::Stats, CHART_BAR, "Статистика"),
                ] {
                    if self.uid != 0 {
                        self.nav(ui, p, i, t, None, None)
                    }
                }
                if self.together.active() && !self.prefs.together.show_dock {
                    let host = self.together.room().is_some_and(|room| room.is_host);
                    let title = if host {
                        "Вы хостите комнату"
                    } else {
                        "Совместное прослушивание"
                    };
                    if pill(ui, title, true) {
                        self.open(Page::Settings, "Настройки");
                        self.view.section = 13;
                    }
                }
                let pins = self.sidebar_catalog_pins();
                let track_pins = self.view.track_pins.tracks.len();
                let visible_playlists = self.playlist_indices(false);
                if self.uid != 0 && self.prefs.show_playlists
                    && (!visible_playlists.is_empty() || track_pins > 0 || !pins.is_empty())
                {
                    ui.add_space(6.);
                    line(ui);
                    ui.add_space(7.);
                    ui.horizontal(|ui| {
                        ui.add_space(12.);
                        label(ui, "ПЛЕЙЛИСТЫ", 11., true, ink_dim());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add_space(12.);
                            label(ui, visible_playlists.len().to_string(), 11., false, ink_muted());
                        });
                    });
                    ui.add_space(4.);
                    let playlists: Vec<_> = visible_playlists.into_iter()
                        .filter(|&i| {
                            let p = &self.playlists[i];
                            !pins.iter().any(|pin| pin.is_playlist(p.owner_uid.unwrap_or(self.uid), p.kind))
                        })
                        .collect();
                    let pinned = pins.len() + track_pins;
                    ScrollArea::vertical()
                        .id_salt("sidebar-playlists")
                        .auto_shrink([false, false])
                        .show_rows(ui, 40., pinned + playlists.len(), |ui, rows| {
                            for i in rows {
                                if i < pins.len() {
                                    self.sidebar_catalog_pin(ui, &pins[i]);
                                    continue;
                                }
                                if i < pinned {
                                    if let Some(track) = self.view.track_pins.tracks.get(i - pins.len()).cloned() {
                                        self.sidebar_track_pin(ui, &track);
                                    }
                                    continue;
                                }
                                let p = self.playlists[playlists[i - pinned]].clone();
                                self.nav(
                                    ui,
                                    Page::Playlist(p.owner_uid.unwrap_or(self.uid), p.kind),
                                    "",
                                    &p.title,
                                    p.cover_url.as_deref().filter(|_| self.prefs.show_covers),
                                    Some(p.track_count),
                                );
                            }
                        });
                }
            });
    }
    pub(super) fn header(&mut self, ctx: &Context) {
        TopBottomPanel::top("header")
            .exact_height(52.)
            .show_separator_line(false)
            .frame(panel())
            .show(ctx, |ui| {
                let bounds = ui.max_rect();
                ui.painter().hline(
                    bounds.x_range(),
                    bounds.bottom() - 0.5,
                    Stroke::new(1.0_f32, divider()),
                );
                ui.horizontal_centered(|ui| {
                    let narrow = bounds.width() < 610.;
                    let start_inset = if narrow { 12. } else { 32. };
                    ui.add_space(start_inset);
                    if !self.back.is_empty() && icon(ui, ARROW_LEFT, "Назад", ink_dim()) {
                        if let Some((p, title, q)) = self.back.pop() {
                            self.query = q;
                            self.load(p, &title)
                        }
                    }
                    let reserved = if self.uid != 0 {
                        if narrow {
                            211.
                        } else {
                            253.
                        }
                    } else {
                        201.
                    };
                    let w = (ui.available_width() - reserved - 12.).clamp(60., 480.);
                    if self.uid != 0
                        && self.prefs.show_search
                        && input(
                            ui,
                            &mut self.query,
                            "\u{e001}   Найти трек, артиста или альбом",
                            vec2(w, 32.),
                            false,
                        )
                        .lost_focus()
                        && ui.input(|i| i.key_pressed(Key::Enter))
                    {
                        self.view.by_line = false;
                        self.open(Page::Search, "Поиск");
                    }
                    drag(ui, ui.available_width() - reserved);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        controls(ui);
                        if self.uid == 0 {
                            if pill(ui, "Войти", false) {
                                self.logout();
                            }
                        } else {
                            self.profile_menu(ui, if narrow { 76. } else { 118. });
                        }
                    });
                });
            });
    }

    fn profile_menu(&mut self, ui: &mut Ui, width: f32) {
        let (r, response) = ui.allocate_exact_size(vec2(width, 32.), Sense::click());
        let id = response.id.with("profile");
        let open = ui.memory(|memory| memory.is_popup_open(id));
        ui.painter().rect_filled(
            r,
            ART_RADIUS,
            if open || response.hovered() {
                surface_hover()
            } else {
                surface()
            },
        );
        let center = r.left_center() + vec2(17., 0.);
        ui.painter()
            .circle_filled(center, 13., if open { divider() } else { surface_hover() });
        let initial: String = self
            .account_display_name()
            .chars()
            .next()
            .unwrap_or('Я')
            .to_uppercase()
            .collect();
        ui.painter()
            .text(center, Align2::CENTER_CENTER, initial, font(13., true), ink_dim());
        let font = font(12., true);
        let name = WidgetText::from(RichText::new(self.account_display_name()).font(font).color(ink())).into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            (width - 51.).max(8.),
            FontSelection::Default,
        );
        ui.painter().galley(
            r.left_center() + vec2(35., -name.size().y / 2.),
            name,
            ink(),
        );
        let c = r.right_center() - vec2(11., 0.);
        ui.painter().add(Shape::line(
            vec![c - vec2(3., 1.), c + vec2(0., 2.), c + vec2(3., -1.)],
            Stroke::new(1.0_f32, ink_muted()),
        ));
        let response = response
            .on_hover_text(self.account_display_name())
            .on_hover_cursor(CursorIcon::PointingHand);
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "Аккаунт"));
        if response.clicked() {
            ui.memory_mut(|memory| memory.toggle_popup(id));
        }
        ui.scope(|ui| {
            let style = ui.style_mut();
            style.visuals.window_fill = surface();
            style.visuals.window_stroke = Stroke::new(1.0_f32, divider());
            style.visuals.menu_corner_radius = CornerRadius::same(10);
            style.spacing.menu_margin = Margin::same(5);
            egui::popup::popup_below_widget(
                ui,
                id,
                &response,
                egui::PopupCloseBehavior::CloseOnClick,
                |ui| {
                    ui.set_width(158.);
                    if super::track_list::menu_item(ui, GEAR, "Настройки") {
                        self.open(Page::Settings, "Настройки");
                        ui.memory_mut(|memory| memory.close_popup());
                    }
                    if super::track_list::menu_item(ui, SIGN_OUT, "Выйти") {
                        ui.memory_mut(|memory| memory.close_popup());
                        self.logout();
                    }
                },
            );
        });
    }
}

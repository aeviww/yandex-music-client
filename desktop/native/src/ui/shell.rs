mod header;
mod navigation;
pub(super) use navigation::route_info;
use super::*;

impl App {
    pub(crate) fn accent(&self) -> Color32 {
        theme::accent()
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
                (studio::corners().covers as f32).min(size / 2.)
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
            .frame(egui::Frame::new().fill(background()))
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
                label(ui, "Привет,", 48., true, ink());
                ui.add_space(-12.);
                label(ui, "это mashiro.", 48., true, ink());
            },
        );
        ui.scope_builder(
            UiBuilder::new().max_rect(Rect::from_min_size(
                pos2(x + width / 2. - 400., y - 90.),
                vec2(400., 300.),
            )),
            |ui| {
                label(ui, "Войти в mashiro", 28., true, ink());
                ui.add_space(18.);
                if self.web_login.as_ref().is_some_and(|request| request.waiting()) {
                    note(ui, "Сайт ждёт подтверждения. Войди в Яндекс, и mashiro сразу предложит войти на сайт.");
                    ui.add_space(12.);
                }
                if self.busy {
                    if self.code.is_empty() {
                        ui.spinner();
                    } else {
                        label(
                            ui,
                            "Введи код на oauth.yandex.ru/device",
                            15.,
                            false,
                            ink_dim(),
                        );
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
                    if (btn(ui, "Войти", 400., 48., accent(), accent_text(accent()), 16.).clicked() || enter)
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
                    let sign_in = btn(ui, "", 400., 52., accent(), accent_text(accent()), 16.);
                    ui.painter().text(
                        sign_in.rect.left_center() + vec2(20., 0.),
                        Align2::LEFT_CENTER,
                        "Войти через Яндекс",
                        font(16., true),
                        accent_text(accent()),
                    );
                    ui.painter().text(
                        sign_in.rect.right_center() - vec2(20., 0.),
                        Align2::RIGHT_CENTER,
                        CARET_RIGHT,
                        font(20., true),
                        accent_text(accent()),
                    );
                    if sign_in.clicked() {
                        self.device()
                    }
                    ui.add_space(6.);
                    label(
                        ui,
                        "Для прослушивания нужен Яндекс Плюс.",
                        14.,
                        false,
                        ink_dim(),
                    );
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
                    error_text(ui, &self.error);
                }
            },
        );
        ui.painter().text(
            pos2(x, ui.max_rect().bottom() - 30.),
            Align2::CENTER_CENTER,
            "Неофициальный клиент Яндекс Музыки. ООО «Яндекс» не связано с проектом.",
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
                studio::corners().cards,
                (if active { surface_hover() } else { surface() }).gamma_multiply(opacity),
            );
        }
        let y = r.center().y;
        let mut play_hit = false;
        if let Some(n) = count {
            let area = Rect::from_center_size(pos2(r.left() + 27., y), Vec2::splat(30.));
            if let Some(id) = cover.and_then(|s| self.art(s)) {
                Image::new((id, area.size()))
                    .corner_radius(studio::corners().cards.saturating_sub(1))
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
    /// `compact` is the center of the icon column when the panel is closed: only covers fit there.
    fn sidebar_extra(&mut self, ui: &mut Ui, compact: Option<f32>) {
        if compact.is_none() && self.together.active() && !self.prefs.together.show_dock {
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
        if compact.is_none() && self.view.creating && self.prefs.show_playlists {
            label(ui, format!("{} · сохранение…", self.new_list.trim()), 12., false, ink_dim());
        }
        let visible_playlists = self.playlist_indices(false);
        if self.uid != 0
            && self.prefs.show_playlists
            && (!visible_playlists.is_empty() || track_pins > 0 || !pins.is_empty())
        {
            ui.add_space(6.);
            line(ui);
            ui.add_space(7.);
            if compact.is_none() {
                ui.horizontal(|ui| {
                    ui.add_space(12.);
                    label(ui, "Плейлисты", 12., false, ink_muted());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(12.);
                        label(
                            ui,
                            visible_playlists.len().to_string(),
                            11.,
                            false,
                            ink_muted(),
                        );
                    });
                });
                ui.add_space(4.);
            }
            let playlists: Vec<_> = visible_playlists
                .into_iter()
                .filter(|&i| {
                    let p = &self.playlists[i];
                    !pins
                        .iter()
                        .any(|pin| pin.is_playlist(p.owner_uid.unwrap_or(self.uid), p.kind))
                })
                .collect();
            let pinned = pins.len() + track_pins;
            ScrollArea::vertical()
                .id_salt("sidebar-playlists")
                .auto_shrink([false, false])
                .scroll_bar_visibility(if compact.is_some() {
                    egui::scroll_area::ScrollBarVisibility::AlwaysHidden
                } else {
                    egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded
                })
                .show_rows(ui, 40., pinned + playlists.len(), |ui, rows| {
                    for i in rows {
                        if i < pins.len() {
                            self.sidebar_catalog_pin(ui, &pins[i], compact);
                            continue;
                        }
                        if i < pinned {
                            if let Some(track) =
                                self.view.track_pins.tracks.get(i - pins.len()).cloned()
                            {
                                self.sidebar_track_pin(ui, &track, compact);
                            }
                            continue;
                        }
                        let p = self.playlists[playlists[i - pinned]].clone();
                        if let Some(center) = compact {
                            self.sidebar_playlist_cover(ui, &p, center);
                            continue;
                        }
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
    }
}

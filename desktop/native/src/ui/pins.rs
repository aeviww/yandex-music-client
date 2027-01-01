use super::track_list::menu_item;
use super::*;

#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct CatalogPins {
    sidebar: Vec<SidebarPin>,
    tracks: HashMap<String, HashSet<String>>,
}

#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Target {
    Playlist(i64, i64),
    Artist(String),
    Wave {
        station: String,
        language: Option<String>,
        mood: Option<String>,
        diversity: Option<String>,
    },
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct SidebarPin {
    target: Target,
    title: String,
    cover: Option<String>,
}

impl SidebarPin {
    pub(super) fn genre(genre: &Genre) -> Self {
        Self {
            target: Target::Wave { station: genre.seed.clone(), language: None, mood: None, diversity: None },
            title: genre.title.clone(),
            cover: None,
        }
    }

    pub(super) fn playlist(owner: i64, kind: i64, title: &str, cover: Option<&str>) -> Self {
        Self {
            target: Target::Playlist(owner, kind),
            title: title.into(),
            cover: cover.map(str::to_owned),
        }
    }

    pub(super) fn is_playlist(&self, owner: i64, kind: i64) -> bool {
        self.target == Target::Playlist(owner, kind)
    }
}

impl App {
    pub(crate) fn playlist_track_pins(
        &self,
        (owner, kind): (i64, i64),
    ) -> Option<&HashSet<String>> {
        self.prefs
            .catalog_pins
            .get(&self.uid)?
            .tracks
            .get(&format!("{owner}:{kind}"))
    }

    pub(crate) fn order_playlist_tracks(
        &self,
        key: (i64, i64),
        tracks: Vec<TrackDto>,
        selected: usize,
    ) -> (Vec<TrackDto>, usize) {
        let Some(pins) = self.playlist_track_pins(key) else {
            return (tracks, selected);
        };
        let mut indexed: Vec<_> = tracks.into_iter().enumerate().collect();
        indexed.sort_by_key(|(_, track)| !pins.contains(&track.id));
        let index = indexed
            .iter()
            .position(|(index, _)| *index == selected)
            .unwrap_or(0);
        (indexed.into_iter().map(|(_, track)| track).collect(), index)
    }

    pub(super) fn toggle_playlist_track_pin(&mut self, (owner, kind): (i64, i64), track: &str) {
        let key = format!("{owner}:{kind}");
        let pins = &mut self.prefs.catalog_pins.entry(self.uid).or_default().tracks;
        let old = pins.get(&key).cloned();
        let tracks = pins.entry(key.clone()).or_default();
        if !tracks.remove(track) {
            tracks.insert(track.to_owned());
        }
        if tracks.is_empty() {
            pins.remove(&key);
        }
        if let Err(error) = self.try_save_prefs() {
            if let Some(account) = self.prefs.catalog_pins.get_mut(&self.uid) {
                if let Some(previous) = old {
                    account.tracks.insert(key, previous);
                } else {
                    account.tracks.remove(&key);
                }
            }
            self.error = format!("Не удалось сохранить закрепление: {error}");
        }
    }

    pub(super) fn sidebar_catalog_pins(&self) -> Vec<SidebarPin> {
        self.prefs
            .catalog_pins
            .get(&self.uid)
            .map(|p| p.sidebar.iter().filter(|pin| match &pin.target {
                Target::Playlist(owner, kind) => !self.prefs.playlist_hidden(self.uid, *owner, *kind),
                _ => true,
            }).cloned().collect())
            .unwrap_or_default()
    }

    pub(super) fn remove_playlist_pin(&mut self, owner:i64, kind:i64) {
        if let Some(account)=self.prefs.catalog_pins.get_mut(&self.uid) {
            account.sidebar.retain(|pin| pin.target != Target::Playlist(owner,kind));
        }
    }

    pub(super) fn rename_playlist_pin(&mut self, owner: i64, kind: i64, title: &str) {
        if let Some(account) = self.prefs.catalog_pins.get_mut(&self.uid) {
            for pin in &mut account.sidebar {
                if pin.target == Target::Playlist(owner, kind) { pin.title = title.into(); }
            }
        }
    }

    pub(super) fn has_sidebar_pin(&self, pin: &SidebarPin) -> bool {
        self.prefs.catalog_pins.get(&self.uid).is_some_and(|p| {
            p.sidebar
                .iter()
                .any(|existing| existing.target == pin.target)
        })
    }

    pub(super) fn sidebar_pin_menu(&mut self, ui: &mut Ui, pin: SidebarPin) {
        let own_playlist = matches!(&pin.target, Target::Playlist(owner, kind) if *owner == self.uid && *kind > 0);
        ui.set_width(if own_playlist { 236. } else { 124. });
        self.sidebar_pin_menu_items(ui, pin);
    }

    pub(super) fn sidebar_pin_menu_items(&mut self, ui: &mut Ui, pin: SidebarPin) {
        if let Target::Playlist(owner, kind) = &pin.target {
            let (owner, kind) = (*owner, *kind);
            if self.uid > 0 && owner == self.uid && kind > 0 {
                if menu_item(ui, MUSIC_NOTES_SIMPLE, "Заменить цензурированные треки") {
                    self.start_replacements(Some((kind, pin.title.clone())));
                    ui.close_menu();
                }
            }
            if self.uid > 0 && kind > 0 {
                let hidden = self.prefs.playlist_hidden(self.uid, owner, kind);
                if menu_item(ui, if hidden { PLUS } else { MINUS }, if hidden { "Показать" } else { "Скрыть" }) {
                    self.prefs.set_playlist_hidden(self.uid, owner, kind, !hidden);
                    if let Err(error) = self.try_save_prefs() {
                        self.prefs.set_playlist_hidden(self.uid, owner, kind, hidden);
                        self.error = format!("Не удалось сохранить скрытые плейлисты: {error}");
                    }
                    ui.close_menu();
                }
            }
        }
        let pinned = self.has_sidebar_pin(&pin);
        if menu_item(
            ui,
            if pinned { PUSH_PIN_SLASH } else { PUSH_PIN },
            if pinned {
                "Открепить"
            } else {
                "Закрепить"
            },
        ) {
            self.toggle_sidebar_pin(pin);
            ui.close_menu();
        }
    }

    pub(super) fn toggle_sidebar_pin(&mut self, pin: SidebarPin) {
        let pins = &mut self.prefs.catalog_pins.entry(self.uid).or_default().sidebar;
        let removed = pins
            .iter()
            .position(|p| p.target == pin.target)
            .map(|index| (index, pins.remove(index)));
        if removed.is_none() {
            pins.insert(0, pin);
        }
        if let Err(error) = self.try_save_prefs() {
            if let Some(account) = self.prefs.catalog_pins.get_mut(&self.uid) {
                if let Some((index, previous)) = removed {
                    account.sidebar.insert(index, previous);
                } else {
                    account.sidebar.remove(0);
                }
            }
            self.error = format!("Не удалось сохранить закрепление: {error}");
        }
    }

    pub(super) fn catalog_pin_for_page(&self) -> Option<SidebarPin> {
        let target = match &self.page {
            Page::Playlist(owner, kind) => Target::Playlist(*owner, *kind),
            Page::Artist(id) => Target::Artist(id.clone()),
            Page::Wave => {
                let info = self.content.station.as_ref();
                Target::Wave {
                    station: self.view.station.clone(),
                    language: info.and_then(|s| s.language.clone()),
                    mood: info.and_then(|s| s.mood_energy.clone()),
                    diversity: info.and_then(|s| s.diversity.clone()),
                }
            }
            _ => return None,
        };
        Some(SidebarPin {
            title: if self.page == Page::Wave {
                self.station_name().to_owned()
            } else {
                self.content.title.clone()
            },
            cover: self.content.cover.clone(),
            target,
        })
    }

    pub(super) fn catalog_pin_button(&mut self, ui: &mut Ui) {
        let Some(pin) = self.catalog_pin_for_page() else {
            return;
        };
        let pinned = self.has_sidebar_pin(&pin);
        if tool_button(
            ui,
            if pinned { PUSH_PIN_SLASH } else { PUSH_PIN },
            if pinned {
                "Открепить"
            } else {
                "Закрепить в сайдбаре"
            },
            if pinned { self.accent() } else { ink_dim() },
        ) {
            self.toggle_sidebar_pin(pin);
        }
    }

    pub(super) fn sidebar_catalog_pin(&mut self, ui: &mut Ui, pin: &SidebarPin, compact: Option<f32>) {
        let (glyph, round) = match &pin.target {
            Target::Playlist(..) => (PLAYLIST, false),
            Target::Artist(_) => (USERS_THREE, true),
            Target::Wave { .. } => (WAVE_SINE, true),
        };
        let cover = pin.cover.as_deref().filter(|_| self.prefs.show_covers);
        let response = if let Some(center) = compact {
            let active = match &pin.target {
                Target::Playlist(owner, kind) => self.page == Page::Playlist(*owner, *kind),
                Target::Artist(id) => self.page == Page::Artist(id.clone()),
                Target::Wave { .. } => false,
            };
            self.sidebar_cover(ui, &pin.title, cover, glyph, round, active, center)
        } else {
            self.sidebar_pin_row(ui, &pin.title, cover, glyph, round)
        };
        response.context_menu(|ui| self.sidebar_pin_menu(ui, pin.clone()));
        if response.clicked() {
            match &pin.target {
                Target::Playlist(owner, kind) => {
                    self.open(Page::Playlist(*owner, *kind), &pin.title)
                }
                Target::Artist(id) => self.open(Page::Artist(id.clone()), &pin.title),
                Target::Wave {
                    station,
                    language,
                    mood,
                    diversity,
                } => {
                    let station = station.clone();
                    let name = pin.title.clone();
                    let settings = (language.clone(), mood.clone(), diversity.clone());
                    if settings == (None, None, None) {
                        self.open_station(station, &name);
                        return;
                    }
                    let api = self.api.clone();
                    let rev = self.rev;
                    let auth = self.auth_rev;
                    let station_for_request = station.clone();
                    self.task(
                        async move {
                            api.set_station_settings(
                                &station_for_request,
                                settings.0.as_deref(),
                                settings.1.as_deref(),
                                settings.2.as_deref(),
                            )
                            .await
                        },
                        move |app, result| {
                            if app.rev == rev && app.auth_rev == auth {
                                match result {
                                    Ok(_) => app.open_station(station, &name),
                                    Err(error) => app.error = error,
                                }
                            }
                        },
                    );
                }
            }
        }
    }

    pub(super) fn sidebar_track_pin(&mut self, ui: &mut Ui, track: &TrackDto, compact: Option<f32>) {
        let cover = track
            .cover_url
            .as_deref()
            .filter(|_| self.prefs.show_covers);
        let response = if let Some(center) = compact {
            self.sidebar_cover(ui, &track.title, cover, MUSIC_NOTES_SIMPLE, false, false, center)
        } else {
            self.sidebar_pin_row(ui, &track.title, cover, MUSIC_NOTES_SIMPLE, false)
        };
        if response.clicked() {
            self.player.queue = self.view.track_pins.tracks.clone();
            self.player.wave = None;
            self.player.fetching = false;
            if let Some(index) = self.player.queue.iter().position(|t| t.id == track.id) {
                self.play(index);
            }
        }
        self.track_menu(response, track, None);
    }

    pub(super) fn sidebar_playlist_cover(&mut self, ui: &mut Ui, p: &PlaylistDto, center: f32) {
        let owner = p.owner_uid.unwrap_or(self.uid);
        let page = Page::Playlist(owner, p.kind);
        let active = self.page == page;
        let cover = p.cover_url.as_deref().filter(|_| self.prefs.show_covers);
        let response = self.sidebar_cover(ui, &p.title, cover, PLAYLIST, false, active, center);
        let pin = SidebarPin::playlist(owner, p.kind, &p.title, p.cover_url.as_deref());
        response.context_menu(|ui| self.sidebar_pin_menu(ui, pin));
        if response.clicked() {
            self.open(page, &p.title);
        }
    }

    /// A playlist or a pin in the closed sidebar: a cover alone, the title is in the tooltip.
    #[allow(clippy::too_many_arguments)]
    fn sidebar_cover(
        &mut self,
        ui: &mut Ui,
        title: &str,
        cover: Option<&str>,
        glyph: &str,
        round: bool,
        active: bool,
        center: f32,
    ) -> Response {
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 40.), Sense::click());
        if active || response.hovered() {
            let fill = if active {
                self.accent().gamma_multiply(0.16)
            } else {
                surface_hover()
            };
            ui.painter().rect_filled(rect, studio::corners().cards, fill);
        }
        let art = Rect::from_center_size(rect.left_center() + vec2(center, 0.), Vec2::splat(32.));
        let radius = if round {
            16.
        } else {
            (studio::corners().covers as f32).min(16.)
        };
        if let Some(texture) = cover.and_then(|url| self.art(url)) {
            Image::new((texture, art.size()))
                .corner_radius(radius)
                .paint_at(ui, art);
        } else {
            ui.painter().rect_filled(art, radius, divider());
            ui.painter().text(
                art.center(),
                Align2::CENTER_CENTER,
                glyph,
                font(16., false),
                if active { self.accent() } else { ink_dim() },
            );
        }
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, title));
        response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(title)
    }

    fn sidebar_pin_row(
        &mut self,
        ui: &mut Ui,
        title: &str,
        cover: Option<&str>,
        glyph: &str,
        round: bool,
    ) -> Response {
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 40.), Sense::click());
        if response.hovered() {
            ui.painter().rect_filled(rect, studio::corners().cards, surface_hover());
        }
        let art = Rect::from_center_size(rect.left_center() + vec2(27., 0.), Vec2::splat(30.));
        let radius = if round { 15. } else { 6. };
        if let Some(texture) = cover.and_then(|url| self.art(url)) {
            Image::new((texture, art.size()))
                .corner_radius(radius)
                .paint_at(ui, art);
        } else {
            ui.painter().rect_filled(art, radius, surface());
            ui.painter().text(
                art.center(),
                Align2::CENTER_CENTER,
                glyph,
                font(14., false),
                ink_dim(),
            );
        }
        let galley = WidgetText::from(RichText::new(title).font(font(13., false)).color(ink()))
            .into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                (rect.width() - 78.).max(1.),
                FontSelection::Default,
            );
        ui.painter().galley(
            rect.left_center() + vec2(50., -galley.size().y / 2.),
            galley,
            ink(),
        );
        ui.painter().text(
            rect.right_center() - vec2(15., 0.),
            Align2::CENTER_CENTER,
            PUSH_PIN,
            font(13., false),
            self.accent(),
        );
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, title));
        response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(title)
    }
}

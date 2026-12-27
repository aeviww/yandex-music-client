mod home_sections;
mod catalog_cards;

use super::*;

const HOME_GAP: f32 = 18.;

struct HomeRow<'a> {
    title: &'a str,
    subtitle: &'a str,
    cover: Option<&'a str>,
    fallback: &'a str,
    tint: Color32,
    round: bool,
    art_size: f32,
    playlist: Option<(i64, i64)>,
}

fn grid_columns(width: f32, minimum: f32) -> usize {
    (((width + HOME_GAP) / (minimum + HOME_GAP)).floor() as usize).clamp(1, 12)
}

fn grid_width(width: f32, columns: usize) -> f32 {
    ((width - HOME_GAP * (columns - 1) as f32) / columns as f32).max(1.)
}

fn track_count(count: i64) -> String {
    let noun = match (count % 100, count % 10) {
        (11..=14, _) => "треков",
        (_, 1) => "трек",
        (_, 2..=4) => "трека",
        _ => "треков",
    };
    format!("{count} {noun}")
}

pub(super) fn home_color(value: Option<&str>) -> Option<Color32> {
    let hex = value?.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let rgb = u32::from_str_radix(hex, 16).ok()?;
    Some(Color32::from_rgb(
        (rgb >> 16) as u8,
        (rgb >> 8) as u8,
        rgb as u8,
    ))
}

fn home_tile_text(ui: &Ui, rect: Rect, left: f32, y: f32, title: &str, subtitle: &str) {
    let available = (rect.right() - left - 4.).max(1.);
    for (text, weight, size, tint, offset) in [
        (title, true, 13., ink(), 0.),
        (subtitle, false, 12., ink_dim(), 17.),
    ] {
        let mut job =
            egui::text::LayoutJob::simple_singleline(text.into(), font(size, weight), tint);
        job.wrap.max_width = available;
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        let galley = ui.painter().layout_job(job);
        ui.painter()
            .galley(pos2(left, y + offset - galley.size().y / 2.), galley, tint);
    }
}

fn chevron(ui: &Ui, center: Pos2, right: bool, tint: Color32) {
    let direction = if right { 1. } else { -1. };
    let tip = center + vec2(2.5 * direction, 0.);
    let start = center - vec2(2.5 * direction, 0.);
    let stroke = Stroke::new(1_f32, tint);
    ui.painter()
        .line_segment([start - vec2(0., 4.5), tip], stroke);
    ui.painter()
        .line_segment([tip, start + vec2(0., 4.5)], stroke);
}

pub(super) fn home_link(ui: &mut Ui, text: &str, all: Option<&str>) -> bool {
    let galley = ui
        .painter()
        .layout_no_wrap(text.into(), font(13., false), Color32::PLACEHOLDER);
    let extra = if all.is_some() { 13. } else { 0. };
    let (rect, response) =
        ui.allocate_exact_size(vec2(galley.size().x + extra, 24.), Sense::click());
    let tint = if response.hovered() || response.has_focus() {
        ink()
    } else {
        ink_dim()
    };
    ui.painter().galley(
        rect.left_center() - vec2(0., galley.size().y * 0.5),
        galley,
        tint,
    );
    if all.is_some() {
        chevron(ui, rect.right_center() - vec2(4., 0.), true, tint);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Link, true, all.unwrap_or(text)));
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn home_shelf(
    ui: &mut Ui,
    key: &str,
    title: &str,
    view_all: Option<&str>,
    count: usize,
    per_page: usize,
) -> (std::ops::Range<usize>, bool) {
    ui.add_space(24.);
    let pages = count.div_ceil(per_page).max(1);
    let id = ui.id().with(("home-shelf-page", key));
    let mut page = ui
        .data_mut(|data| data.get_temp::<usize>(id).unwrap_or(0))
        .min(pages - 1);
    let mut all = false;
    ui.horizontal(|ui| {
        label(ui, title, 18., true, ink());
        if view_all.is_some() {
            ui.add_space(4.);
            all = home_link(ui, "Все", view_all);
        }
        if pages > 1 {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let arrow = |ui: &mut Ui, right: bool, enabled: bool| {
                    let tip = if right {
                        "Следующая страница"
                    } else {
                        "Предыдущая страница"
                    };
                    let (rect, response) = ui
                        .add_enabled_ui(enabled, |ui| {
                            ui.allocate_exact_size(vec2(26., 26.), Sense::click())
                        })
                        .inner;
                    let tint = if !enabled {
                        ink_muted()
                    } else if response.hovered() || response.has_focus() {
                        ink()
                    } else {
                        ink_dim()
                    };
                    if enabled && response.hovered() {
                        ui.painter().circle_filled(rect.center(), 13., surface());
                    }
                    chevron(ui, rect.center(), right, tint);
                    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, tip));
                    response
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text(tip)
                        .clicked()
                };
                if arrow(ui, true, page + 1 < pages) {
                    page += 1;
                }
                if arrow(ui, false, page > 0) {
                    page -= 1;
                }
                label(ui, format!("{} / {pages}", page + 1), 12., false, ink_dim());
            });
        }
    });
    ui.data_mut(|data| data.insert_temp(id, page));
    ui.add_space(12.);
    (page * per_page..((page + 1) * per_page).min(count), all)
}

impl App {
    pub(super) fn home_history(&self) -> Vec<Play> {
        let mut seen = HashSet::new();
        self.prefs
            .stats
            .iter()
            .rev()
            .filter(|p| {
                p.seconds >= 20.
                    && !p.id.starts_with("local:")
                    && !p.id.starts_with("neuro:")
                    && seen.insert(p.id.as_str())
            })
            .take(14)
            .cloned()
            .collect()
    }

    pub(super) fn play_recent(&mut self, play: &Play) {
        let api = self.api.clone();
        let id = play.id.clone();
        self.play_home_tracks(async move { api.tracks_by_ids(&[id]).await });
    }

    fn play_home_album(&mut self, id: String) {
        let api = self.api.clone();
        self.play_home_tracks(async move { api.album(&id).await.map(|album| album.tracks) });
    }

    fn play_home_tracks(
        &mut self,
        tracks: impl std::future::Future<Output = Result<Vec<TrackDto>, String>> + Send + 'static,
    ) {
        let auth = self.auth_rev;
        let serial = self.player.serial;
        self.view.playlist_play_rev += 1;
        let revision = self.view.playlist_play_rev;
        self.task(tracks, move |app, result| {
            if auth == app.auth_rev
                && serial == app.player.serial
                && revision == app.view.playlist_play_rev
            {
                match result {
                    Ok(tracks) if !tracks.is_empty() => {
                        app.player.queue = tracks;
                        app.player.wave = None;
                        app.player.fetching = false;
                        app.play(0);
                    }
                    Ok(_) => app.error = "Трек недоступен".into(),
                    Err(error) => app.error = error,
                }
            }
        });
    }

    pub(super) fn home_page(&mut self, ui: &mut Ui) {
        use chrono::Timelike;
        let greeting = match chrono::Local::now().hour() {
            0..=5 => "доброй ночи",
            6..=11 => "доброе утро",
            12..=17 => "добрый день",
            _ => "добрый вечер",
        };
        let mut destination = None;
        ui.horizontal(|ui| {
            label(ui, greeting, 28., true, ink());
            if ui.available_width() >= 160. {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if home_link(ui, "Поиск", None) {
                        destination = Some((Page::Search, "Поиск"));
                    }
                    ui.add_space(12.);
                    if home_link(ui, "Коллекция", None) {
                        destination = Some((Page::Collection, "Коллекция"));
                    }
                });
            }
        });
        if let Some((page, title)) = destination {
            self.open(page, title);
            return;
        }

        ui.add_space(18.);
        let recent = self.home_history();
        let available = ui.available_width();
        let height = (ui.ctx().screen_rect().height() * 0.19).clamp(120., 184.);
        if self.current().is_some() || !recent.is_empty() {
            let feature = recent.first();
            if available >= 640. {
                let half = (available - 24.) / 2.;
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 24.;
                    ui.allocate_ui_with_layout(
                        vec2(half, height),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(half);
                            self.resume_card(ui, feature, height);
                        },
                    );
                    ui.allocate_ui_with_layout(
                        vec2(half, height),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(half);
                            self.home_wave(
                                ui,
                                height,
                                feature.and_then(|play| play.cover.as_deref()),
                            );
                        },
                    );
                });
            } else {
                self.resume_card(ui, feature, height);
                ui.add_space(12.);
                self.home_wave(ui, height, feature.and_then(|play| play.cover.as_deref()));
            }
        } else {
            self.home_wave(ui, height, None);
        }
        if self.page != Page::Home {
            return;
        }

        ui.add_space(17.);
        line(ui);
        self.compact_playlists(ui);
        if self.page == Page::Home {
            self.release_shelf(ui);
        }
        if self.page == Page::Home {
            self.wheel_shelf(ui, true);
        }
        if self.page == Page::Home {
            self.neuro_cards(ui);
            self.recent_shelf(ui, &recent);
        }
        if self.page == Page::Home {
            self.wheel_shelf(ui, false);
        }
        ui.add_space(24.);
    }
}

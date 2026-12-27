use super::*;
use chrono::{Local, NaiveDate, TimeZone};
fn day(at: i64) -> Option<NaiveDate> {
    Local.timestamp_opt(at, 0).single().map(|d| d.date_naive())
}
#[derive(Default)]
struct Rank {
    plays: usize,
    seconds: f64,
    index: usize,
}
struct Summary {
    values: Vec<f64>,
    plays: usize,
    unique: usize,
    tracks: Vec<Rank>,
    artists: Vec<Rank>,
    first: NaiveDate,
}
impl Summary {
    fn new(events: &[Play], today: NaiveDate, days: usize) -> Self {
        let first = today - chrono::Duration::days(days as i64 - 1);
        let mut v = vec![0.; days];
        let mut tracks = HashMap::new();
        let mut artists = HashMap::new();
        let mut plays = 0;
        for (i, e) in events.iter().enumerate() {
            let Some(date) = day(e.at) else { continue };
            let d = (date - first).num_days();
            if d < 0 || d >= days as i64 {
                continue;
            }
            v[d as usize] += e.seconds;
            let count = usize::from(e.seconds >= 20.);
            plays += count;
            for (map, key) in [(&mut tracks, &e.id), (&mut artists, &e.by)] {
                let r = map.entry(key).or_insert_with(Rank::default);
                r.seconds += e.seconds;
                r.plays += count;
                r.index = i;
            }
        }
        Self {
            first,
            values: v,
            plays,
            unique: tracks.values().filter(|t| t.plays > 0).count(),
            tracks: tracks.into_values().collect(),
            artists: artists.into_values().collect(),
        }
    }
}
impl App {
    pub(crate) fn begin_stats(&mut self) {
        self.view.last_tick = None;
        self.view.active = None;
        if !self.prefs.track_stats {
            return;
        }
        let Some(t) = self.current().cloned() else {
            return;
        };
        if crate::together::is_room_file(&t.id) {
            return;
        }
        let at = Local::now().timestamp();
        self.view.active = Some(self.player.serial);
        let stats = &mut self.prefs.stats;
        if stats.last().is_some_and(|e| e.id == t.id && at - e.at < 4) {
            return;
        }
        stats.push(Play {
            album_id: t.album_id.clone(),
            at,
            artist_id: t.artists.first().map(|a| a.id.clone()).unwrap_or_default(),
            by: artist(&t),
            title: t.title,
            id: t.id,
            cover: t.cover_url,
            seconds: 0.,
        });
        if stats.len() > 4000 {
            stats.drain(..800);
        }
        self.save_prefs();
    }
    pub(super) fn tick_stats(&mut self, ctx: &Context) {
        let now = ctx.input(|i| i.time);
        if !self.playing()
            || !self.prefs.track_stats
            || self.view.active != Some(self.player.serial)
        {
            self.view.last_tick = None;
            return;
        }
        if let Some(last) = self.view.last_tick.replace(now) {
            let dt = now - last;
            if dt > 0. && dt <= 6. {
                if let Some(e) = self.prefs.stats.last_mut() {
                    e.seconds += dt;
                }
            }
            if now - self.view.persisted > 4. {
                self.view.persisted = now;
                self.save_prefs()
            }
        }
    }
    pub(super) fn statistics(&mut self, ui: &mut Ui) {
        let a = self.accent();
        let idx = self.view.days.min(2);
        let days = [7, 30, 365][idx];
        let period = ["Неделя", "Месяц", "Год"][idx];
        let today = Local::now().date_naive();
        ui.horizontal(|ui| {
            label(ui, "Статистика", 28., true, ink());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if pill(ui, "Очистить", false) {
                    self.view.clear = true
                }
                for i in (0..3).rev() {
                    if pill(ui, ["Неделя", "Месяц", "Год"][i], i == idx) {
                        self.view.days = i;
                    }
                }
            });
        });
        label(
            ui,
            format!(
                "{} · история хранится только на этом компьютере",
                period.to_lowercase()
            ),
            13.,
            false,
            ink_dim(),
        );
        ui.add_space(15.);
        ui.horizontal(|ui| {
            for (i, title) in ["Обзор", "История прослушиваний"].iter().enumerate()
            {
                let r = ui
                    .add(
                        Label::new(
                            RichText::new(*title)
                                .font(font(14., self.tab == i))
                                .color(if self.tab == i { ink() } else { ink_dim() }),
                        )
                        .sense(Sense::click()),
                    )
                    .on_hover_cursor(CursorIcon::PointingHand);
                if r.clicked() {
                    self.tab = i
                }
                if self.tab == i {
                    ui.painter().line_segment(
                        [
                            r.rect.left_bottom() + vec2(0., 10.),
                            r.rect.right_bottom() + vec2(0., 10.),
                        ],
                        (2., a),
                    );
                }
                ui.add_space(18.);
            }
        });
        ui.add_space(6.);
        line(ui);
        ui.add_space(14.);
        if self.view.clear {
            Modal::new(Id::new("Очистить статистику?"))
                .frame(
                    egui::Frame::new()
                        .fill(Color32::from_rgb(25, 25, 28))
                        .corner_radius(16.)
                        .inner_margin(24),
                )
                .show(ui.ctx(), |ui| {
                    ui.set_width(360.);
                    label(ui, "Очистить статистику?", 20., true, ink());
                    ui.add_space(10.);
                    ui.label("Будет удалена вся история на этом компьютере.");
                    ui.horizontal(|ui| {
                        if pill(ui, "Отмена", false) {
                            self.view.clear = false
                        }
                        if pill(ui, "Очистить", true) {
                            self.prefs.stats.clear();
                            self.prefs.history.clear();
                            self.view.active = None;
                            self.view.clear = false;
                            self.save_prefs();
                        }
                    });
                });
        }
        let mut s = Summary::new(&self.prefs.stats, today, days);
        if self.tab == 1 {
            let mut previous = None;
            for i in (0..self.prefs.stats.len()).rev() {
                let e = &self.prefs.stats[i];
                if e.seconds < 20. {
                    continue;
                }
                let Some(date) = day(e.at) else { continue };
                if date < s.first || date > today {
                    continue;
                }
                if previous != Some(date) {
                    heading(ui, &date.format("%d.%m.%Y").to_string());
                    previous = Some(date)
                }
                let time = Local
                    .timestamp_opt(e.at, 0)
                    .single()
                    .unwrap()
                    .format("%H:%M")
                    .to_string();
                self.stat_row(ui, i, &time, None);
            }
            let mut old = false;
            for (t, by, at) in &self.prefs.history {
                if day(*at as i64).is_some_and(|d| d >= s.first && d <= today) {
                    if !old {
                        heading(ui, "Ранние запуски без данных о времени прослушивания");
                        old = true
                    }
                    label(ui, format!("{t}   ·   {by}"), 13., false, ink_dim());
                }
            }
            if previous.is_none() && !old {
                label(ui, "За этот период прослушиваний нет", 14., false, ink_dim())
            }
            return;
        }
        let total = s.values.iter().sum::<f64>();
        let active = s.values.iter().filter(|v| **v > 0.).count();
        let cards = [
            (
                "ЧАСОВ ПРОСЛУШАНО",
                format!("{:.1} ч", total / 3600.),
                period.to_lowercase(),
            ),
            (
                "ПРОСЛУШИВАНИЙ",
                s.plays.to_string(),
                "засчитанных воспроизведений".into(),
            ),
            (
                "УНИКАЛЬНЫХ ТРЕКОВ",
                s.unique.to_string(),
                format!("Активных дней — {active}"),
            ),
            (
                "СРЕДНЕЕ ЗА ДЕНЬ",
                format!("{:.1} мин", total / 60. / days as f64),
                "по дням периода".into(),
            ),
        ];
        let cols = if ui.available_width() < 630. { 2 } else { 4 };
        line(ui);
        for group in cards.chunks(cols) {
            ui.columns(cols, |uis| {
                for (i, (name, value, sub)) in group.iter().enumerate() {
                    let ui = &mut uis[i];
                    if i > 0 {
                        let p = ui.next_widget_position();
                        ui.painter()
                            .line_segment([p, p + vec2(0., 91.)], (1., divider()));
                    }
                    panel()
                        .inner_margin(Margin::symmetric(14, 12))
                        .show(ui, |ui| {
                            label(ui, *name, 11., true, ink_dim());
                            label(ui, value, 22., true, ink());
                            label(ui, sub, 11., false, ink_dim());
                        });
                }
            });
            line(ui);
        }
        ui.add_space(17.);
        ui.horizontal(|ui| {
            label(ui, "Минуты по дням", 16., true, ink());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                label(
                    ui,
                    format!("{:.0} мин за период", total / 60.),
                    12.,
                    false,
                    ink_dim(),
                )
            });
        });
        let (area, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 202.), Sense::hover());
        let chart = Rect::from_min_max(area.min + vec2(42., 16.), area.max - vec2(18., 28.));
        let peak = (s.values.iter().copied().fold(0., f64::max) / 60.)
            .ceil()
            .max(1.) as f32;
        let painter = ui.painter();
        for i in 0..3 {
            let y = chart.bottom() - i as f32 * chart.height() / 2.;
            painter.line_segment([pos2(chart.left(), y), pos2(chart.right(), y)], (1., divider()));
            painter.text(
                pos2(area.left(), y),
                Align2::LEFT_CENTER,
                format!("{:.0}", peak * i as f32 / 2.),
                font(11., false),
                ink_dim(),
            );
        }
        let mut mesh = Mesh::default();
        let mut points = vec![];
        for (i, v) in s.values.iter().enumerate() {
            let x = chart.left() + chart.width() * i as f32 / (days - 1) as f32;
            let y =
                chart.bottom() - chart.height() * (*v as f32 / 60. / peak) * self.transition(0.3);
            points.push(pos2(x, y));
            mesh.colored_vertex(pos2(x, y), a.gamma_multiply(0.36));
            mesh.colored_vertex(pos2(x, chart.bottom()), Color32::TRANSPARENT);
            if i > 0 {
                let k = 2 * i as u32;
                mesh.add_triangle(k - 2, k - 1, k);
                mesh.add_triangle(k, k - 1, k + 1);
            }
            if i % ((days - 1).div_ceil(7)) == 0 || i == days - 1 && days == 7 {
                painter.text(
                    pos2(x, chart.bottom() + 16.),
                    Align2::CENTER_CENTER,
                    (s.first + chrono::Duration::days(i as i64)).format("%d.%m"),
                    font(11., false),
                    ink_dim(),
                );
            }
        }
        painter.add(Shape::mesh(mesh));
        if let Some(p) = response.hover_pos() {
            let j = (((p.x - chart.left()) / chart.width()).clamp(0., 1.) * (days - 1) as f32)
                .round() as usize;
            painter.circle_filled(points[j], 4., a);
            response.on_hover_text(format!(
                "{} · {:.1} мин",
                (s.first + chrono::Duration::days(j as i64)).format("%d.%m.%Y"),
                s.values[j] / 60.
            ));
        }
        painter.add(Shape::line(points, Stroke::new(2.0_f32, a)));
        ui.add_space(16.);
        ui.columns(2, |cols| {
            for (k, list) in [&mut s.tracks, &mut s.artists].into_iter().enumerate() {
                let ui = &mut cols[k];
                let sort = &mut self.view.sort[k];
                ui.horizontal_wrapped(|ui| {
                    label(ui, ["Топ треков", "Топ исполнителей"][k], 16., true, ink());
                    for (value, title) in [(false, "По времени"), (true, "По прослушиваниям")]
                    {
                        if pill(ui, title, *sort == value) {
                            *sort = value
                        }
                    }
                });
                let by_plays = *sort;
                list.sort_by(|a, b| {
                    if by_plays {
                        b.plays.cmp(&a.plays)
                    } else {
                        b.seconds.total_cmp(&a.seconds)
                    }
                    .then(b.index.cmp(&a.index))
                });
                let max = list
                    .first()
                    .map_or(1., |r| if by_plays { r.plays as f64 } else { r.seconds })
                    .max(1.);
                for (i, r) in list.iter().take(10).enumerate() {
                    let v = if by_plays { r.plays as f64 } else { r.seconds };
                    let txt = if by_plays {
                        r.plays.to_string()
                    } else {
                        format!("{:.1} мин", r.seconds / 60.)
                    };
                    self.stat_row(
                        ui,
                        r.index,
                        &(i + 1).to_string(),
                        Some((k, txt, (v / max) as f32)),
                    );
                }
            }
        });
    }
    pub(super) fn stat_row(
        &mut self,
        ui: &mut Ui,
        i: usize,
        num: &str,
        rank: Option<(usize, String, f32)>,
    ) {
        let e = self.prefs.stats[i].clone();
        let w = ui.available_width();
        let (r, res) = ui.allocate_exact_size(vec2(w, 47.), Sense::click());
        if !ui.is_rect_visible(r) {
            return;
        }
        let y = r.center().y;
        let left = r.left();
        let artist = rank.as_ref().is_some_and(|v| v.0 == 1);
        if res.hovered() {
            ui.painter().rect_filled(r, 8., surface());
        }
        ui.painter().text(
            pos2(left + 5., y),
            Align2::LEFT_CENTER,
            num,
            font(12., false),
            ink_dim(),
        );
        let x = left + if rank.is_some() { 32. } else { 55. };
        if let Some(tex) = e.cover.as_deref().and_then(|v| self.art(v)) {
            Image::new((tex, Vec2::splat(34.)))
                .corner_radius(if artist { 17. } else { 7. })
                .paint_at(ui, Rect::from_min_size(pos2(x, y - 17.), Vec2::splat(34.)));
        }
        let mut clip = r;
        clip.max.x -= 80.;
        let p = ui.painter().with_clip_rect(clip.intersect(ui.clip_rect()));
        p.text(
            pos2(x + 44., y - 9.),
            Align2::LEFT_CENTER,
            if artist { &e.by } else { &e.title },
            font(13., true),
            ink(),
        );
        if !artist {
            p.text(
                pos2(x + 44., y + 9.),
                Align2::LEFT_CENTER,
                &e.by,
                font(12., false),
                ink_dim(),
            );
        }
        let value = if let Some((_, txt, f)) = rank {
            if artist {
                p.line_segment(
                    [
                        pos2(x + 44., y + 9.),
                        pos2(x + 44. + (clip.right() - x - 44.) * f, y + 9.),
                    ],
                    (3., self.accent()),
                );
            }
            txt
        } else {
            clock((e.seconds * 1000.) as i64)
        };
        ui.painter().text(
            r.right_center() - vec2(8., 0.),
            Align2::RIGHT_CENTER,
            value,
            font(12., false),
            ink_dim(),
        );
        let point = res.interact_pointer_pos();
        if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            let t = TrackDto {
                id: e.id,
                title: e.title,
                artists: vec![ArtistDto {
                    id: e.artist_id,
                    name: e.by,
                    cover_url: None,
                }],
                album_id: e.album_id,
                cover_url: e.cover,
                available: true,
                ..Default::default()
            };
            if let Some(p) = point.filter(|p| p.x > x + 44.) {
                if artist || p.y >= y {
                    if t.artists[0].id.is_empty() {
                        self.query = t.artists[0].name.clone();
                        self.open(Page::Search, "Поиск");
                        return;
                    }
                }
                if self.route_text(&t, !artist && p.y < y) {
                    return;
                }
            }
            self.player.queue = vec![t];
            self.player.wave = None;
            self.play(0);
        }
    }
}
#[test]
fn stats_threshold_and_period() {
    let today = Local::now().date_naive();
    let at = Local::now().timestamp();
    let events = [
        (at, 19.9, "a"),
        (at, 20., "b"),
        (at, 50., "b"),
        (at - 86400 * 9, 120., "c"),
    ]
    .map(|(at, seconds, id)| Play {
        at,
        seconds,
        id: id.into(),
        ..Default::default()
    });
    let week = Summary::new(&events, today, 7);
    assert_eq!((week.plays, week.unique), (2, 1));
    assert_eq!(week.values[6], 89.9);
    assert_eq!(Summary::new(&events, today, 30).plays, 3);
}

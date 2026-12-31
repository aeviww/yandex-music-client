use super::*;

const ROW: f32 = 50.;

/// «26 треков · 1 ч 32 мин»
fn summary(tracks: &[TrackDto]) -> String {
    let minutes = tracks.iter().filter_map(|t| t.duration_ms).sum::<i64>() / 60_000;
    let count = format!("{} {}", tracks.len(), plural(tracks.len(), ["трек", "трека", "треков"]));
    match (minutes / 60, minutes % 60) {
        (0, 0) => count,
        (0, m) => format!("{count} · {m} мин"),
        (h, m) => format!("{count} · {h} ч {m} мин"),
    }
}

fn plural(n: usize, forms: [&str; 3]) -> &str {
    match (n % 10, n % 100) {
        (1, r) if r != 11 => forms[0],
        (2..=4, r) if !(12..=14).contains(&r) => forms[1],
        _ => forms[2],
    }
}

impl App {
    pub(super) fn queue_drawer(&mut self, ctx: &Context) {
        SidePanel::right("queue-drawer")
            .exact_width((ctx.screen_rect().width() * 0.29).clamp(280., 360.))
            .resizable(false)
            .show_separator_line(false)
            .frame(panel().inner_margin(Margin { left: 14, right: 12, top: 14, bottom: 8 }))
            .show(ctx, |ui| {
                let edge = ui.max_rect().expand2(vec2(14., 14.));
                ui.painter().vline(edge.left(), edge.y_range(), Stroke::new(1_f32, divider()));
                self.queue_header(ui);
                ui.add_space(12.);
                self.queue_now(ui);
                self.queue_rows(ui, ctx);
            });
    }

    fn queue_header(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.set_height(30.);
            label(ui, "Очередь", 18., true, ink());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.;
                if icon(ui, X, "Закрыть очередь", ink_dim()) {
                    self.view.drawer = false;
                }
                if !self.player.queue.is_empty()
                    && icon(ui, LIST_PLUS, "Сохранить очередь в плейлист", ink_dim())
                {
                    self.view.queue_playlist_tracks = Some(queue_playlist::entries(&self.player.queue));
                    self.view.create = true;
                }
                if self.uid > 0 {
                    self.device_queue_menu(ui);
                }
            });
        });
    }

    fn queue_now(&mut self, ui: &mut Ui) {
        let Some(track) = self.current().cloned() else { return };
        egui::Frame::new()
            .fill(surface())
            .corner_radius(studio::corners().cards)
            .inner_margin(10)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.;
                    let cover = self.cover(ui, track.cover_url.as_deref(), 64., false);
                    if cover.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        if let Some(url) = track.cover_url_large.clone().or_else(|| track.cover_url.clone()) {
                            self.open_artwork(&track.title, [url]);
                        }
                    }
                    let width = ui.available_width();
                    ui.allocate_ui_with_layout(
                        vec2(width, 64.),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(width);
                            ui.spacing_mut().item_spacing.y = 2.;
                            ui.add_space(4.);
                            label(ui, "Сейчас играет", 11., false, self.accent());
                            self.links(ui, &track, 14.5, 12.5);
                        },
                    );
                });
            });
    }

    fn queue_rows(&mut self, ui: &mut Ui, ctx: &Context) {
        let total = self.player.queue.len();
        let active = self.player.index;
        if total == 0 {
            ui.add_space(60.);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(QUEUE).font(font(30., false)).color(ink_muted()));
                ui.add_space(8.);
                label(ui, "Очередь пуста", 15., true, ink());
                note(ui, "Включи трек, альбом или «Мою волну».");
            });
            return;
        }
        ui.add_space(14.);
        ui.horizontal(|ui| {
            let next = &self.player.queue[(active + 1).min(total)..];
            let text = if next.is_empty() { "Это последний трек".to_owned() } else { format!("Далее {}", summary(next)) };
            label(ui, text, 12., false, ink_dim());
        });
        ui.add_space(8.);
        let mut changed = false;
        if total > 6 || !self.view.queue_filter.is_empty() {
            ui.horizontal(|ui| {
                let clear = if self.view.queue_filter.is_empty() { 0. } else { 36. };
                let width = ui.available_width() - clear;
                changed = field(ui, &mut self.view.queue_filter, "\u{e001} Найти в очереди", width, false).changed();
                if clear > 0. && icon(ui, X, "Очистить поиск", ink_dim()) {
                    self.view.queue_filter.clear();
                    changed = true;
                }
            });
            ui.add_space(8.);
        }
        let filtered = !self.view.queue_filter.trim().is_empty();
        let matches = filtered
            .then(|| track_list::matching_rows(&self.player.queue, &self.view.queue_filter, total));
        let count = matches.as_ref().map_or(total, Vec::len);
        if count == 0 {
            ui.add_space(24.);
            ui.vertical_centered(|ui| {
                label(ui, "Ничего не найдено", 14., true, ink());
                ui.add_space(8.);
                if pill(ui, "Показать всю очередь", false) {
                    self.view.queue_filter.clear();
                    ctx.data_mut(|d| d.remove::<usize>(Id::new("queue-drawer-active")));
                }
            });
            return;
        }
        let last = ctx.data_mut(|data| {
            let id = Id::new("queue-drawer-active");
            let last = data.get_temp::<usize>(id);
            data.insert_temp(id, active);
            last
        });
        ui.spacing_mut().item_spacing.y = 2.;
        let mut scroll = ScrollArea::vertical().id_salt("queue-list").auto_shrink(false);
        if filtered && changed {
            scroll = scroll.vertical_scroll_offset(0.);
        } else if !filtered && (changed || last != Some(active)) {
            // The current track goes first, with a glimpse of the one before it.
            let stride = ROW + ui.spacing().item_spacing.y;
            scroll = scroll.vertical_scroll_offset((active as f32 * stride - ROW * 0.5).max(0.));
        }
        let mut remove = None;
        scroll.show_rows(ui, ROW, count, |ui, range| {
            for row in range {
                let i = matches.as_ref().map_or(row, |ids| ids[row]);
                self.queue_row(ui, i, &mut remove);
            }
        });
        if let Some(i) = remove {
            self.remove_from_queue(i);
        }
    }

    fn queue_row(&mut self, ui: &mut Ui, i: usize, remove: &mut Option<usize>) {
        let active = self.player.index;
        let track = self.player.queue[i].clone();
        let selected = i == active;
        let played = i < active;
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
        // The row stays lit while the pointer is on its remove button.
        let hovered = response.contains_pointer();
        let accent = self.accent();
        if selected {
            ui.painter().rect_filled(rect, studio::corners().rows, accent.gamma_multiply(0.13));
        } else if hovered {
            ui.painter().rect_filled(rect, studio::corners().rows, surface_hover());
        }
        let art = Rect::from_center_size(rect.left_center() + vec2(27., 0.), Vec2::splat(38.));
        let radius = (studio::corners().covers as f32).min(9.);
        let tint = if played { Color32::from_white_alpha(120) } else { Color32::WHITE };
        if let Some(texture) = track.cover_url.as_deref().and_then(|url| self.art(url)) {
            Image::new((texture, art.size())).corner_radius(radius).tint(tint).paint_at(ui, art);
        } else {
            ui.painter().rect_filled(art, radius, raised());
            ui.painter().text(art.center(), Align2::CENTER_CENTER, MUSIC_NOTES_SIMPLE, font(15., false), ink_dim());
        }
        if hovered || selected {
            ui.painter().rect_filled(art, radius, Color32::from_black_alpha(120));
            let glyph = if selected && self.playing() { PAUSE_FILL } else { PLAY_FILL };
            ui.painter().text(art.center(), Align2::CENTER_CENTER, glyph, font(14., false), Color32::WHITE);
        }
        let removable = hovered && !selected && !self.together.guest();
        let side = 44.;
        let width = (rect.width() - 56. - side).max(1.);
        let title = if selected { accent } else if played { ink_dim() } else { ink() };
        for (value, size, heavy, color, y) in [
            (track.title.clone(), 13.5, selected, title, -9.),
            (artist(&track), 12., false, if played { ink_muted() } else { ink_dim() }, 10.),
        ] {
            let mut job = egui::text::LayoutJob::simple_singleline(value, font(size, heavy), color);
            job.wrap = egui::text::TextWrapping::truncate_at_width(width);
            let galley = ui.painter().layout_job(job);
            ui.painter().galley(rect.left_center() + vec2(56., y - galley.size().y / 2.), galley, color);
        }
        if removable {
            let at = Rect::from_center_size(rect.right_center() - vec2(20., 0.), Vec2::splat(28.));
            let mut corner = ui.new_child(UiBuilder::new().id_salt(("remove", i)).max_rect(at));
            let button = btn(&mut corner, X, 28., 28., Color32::TRANSPARENT, ink_dim(), 13.);
            button.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "Убрать из очереди"));
            if button.on_hover_text("Убрать из очереди").clicked() {
                *remove = Some(i);
                return;
            }
        } else if let Some(ms) = track.duration_ms.filter(|ms| *ms > 0) {
            ui.painter().text(rect.right_center() - vec2(10., 0.), Align2::RIGHT_CENTER, clock(ms), font(11.5, false), ink_muted());
        }
        if response.clicked() {
            if selected {
                self.toggle()
            } else {
                self.play(i)
            }
        }
        self.track_menu(response.on_hover_cursor(CursorIcon::PointingHand), &track, None);
    }
}

#[test]
fn queue_summary_reads_naturally() {
    let track = |ms| TrackDto { duration_ms: Some(ms), ..Default::default() };
    assert_eq!(summary(&[track(0)]), "1 трек");
    assert_eq!(summary(&[track(200_000), track(200_000)]), "2 трека · 6 мин");
    assert_eq!(summary(&vec![track(600_000); 11]), "11 треков · 1 ч 50 мин");
}

use super::*;
use crate::replacement::{self, History, Preview, Progress, Row};
use std::sync::atomic::Ordering;

#[derive(Default)]
pub(crate) struct ReplacementDialog {
    pub(super) open: bool,
    scope: Option<(i64, String)>,
    busy: Option<Progress>,
    preview: Preview,
    message: String,
    history: Vec<String>,
    restoring: bool,
    allowed: bool,
}
impl App {
    pub(super) fn start_replacements(&mut self, scope: Option<(i64, String)>) {
        let uid = self.uid;
        if self.view.replacements.busy.is_some() {
            return;
        }
        let progress = Progress::default();
        self.view.replacements = ReplacementDialog {
            open: true,
            scope: scope.clone(),
            ..Default::default()
        };
        let d = &mut self.view.replacements;
        if uid <= 0 {
            d.message = "Войди в Яндекс Музыку".into();
            return;
        }
        match History::load(uid) {
            Ok(h) => d.history = h.last(),
            Err(e) => {
                d.preview.errors.push(e);
                return;
            }
        }
        d.busy = Some(progress.clone());
        let api = self.api.clone();
        let auth = self.auth_rev;
        self.task(
            async move { replacement::scan(&api, uid, scope, &progress).await },
            move |a, result| {
                if a.uid != uid || a.auth_rev != auth {
                    return;
                }
                let d = &mut a.view.replacements;
                d.busy = None;
                match result {
                    Ok(v) => {
                        d.preview = v;
                        if d.preview.rows.is_empty() {
                            d.message = "Нет треков для замены".into()
                        }
                    }
                    Err(e) => d.preview.errors.push(e),
                }
            },
        );
    }
    fn run_replacements(&mut self, restore: bool) {
        let uid = self.uid;
        let auth = self.auth_rev;
        let d = &mut self.view.replacements;
        if uid <= 0 || d.busy.is_some() {
            return;
        }
        if !self.view.playlist_edits.is_empty()
            || !self.view.rating_pending.is_empty()
            || !self.view.pending_actions.is_empty()
        {
            d.message = "Дождись завершения предыдущих изменений".into();
            return;
        }
        let rows: Vec<_> = d
            .preview
            .rows
            .iter()
            .filter(|r| r.selected && r.ready())
            .cloned()
            .collect();
        if !restore && (rows.is_empty() || (!d.allowed && rows.iter().any(|r| r.file.is_some()))) {
            return;
        }
        let p = Progress::default();
        d.busy = Some(p.clone());
        d.restoring = false;
        d.preview = Preview::default();
        d.message.clear();
        let api = self.api.clone();
        self.task(
            async move {
                if restore {
                    replacement::undo(&api, uid, &p).await
                } else {
                    replacement::apply(&api, uid, rows, &p).await
                }
            },
            move |app, result| {
                if app.auth_rev != auth || app.uid != uid {
                    return;
                }
                let d = &mut app.view.replacements;
                d.busy = None;
                match result {
                    Ok(s) => d.message = s,
                    Err(e) => d.preview.errors.push(e),
                }
                match History::load(uid) {
                    Ok(h) => d.history = h.last(),
                    Err(e) => d.preview.errors.push(e),
                }
                app.rating_rev += 1;
                let rev = app.rating_rev;
                let api = app.api.clone();
                app.task(
                    async move { tokio::try_join!(api.liked_ids(uid), api.playlists(uid)) },
                    move |app, result| {
                        if app.auth_rev != auth || app.uid != uid || app.rating_rev != rev {
                            return;
                        }
                        if let Ok((likes, lists)) = result {
                            app.liked = likes.into_iter().collect();
                            app.playlists = lists;
                            app.view.catalog_cache.save_playlist_index(&app.playlists);
                        }
                    },
                );
                if matches!(app.page, Page::Playlist(..) | Page::Liked | Page::Library) {
                    app.load(app.page.clone(), &app.content.title.clone());
                }
            },
        );
    }
    pub(super) fn replacement_dialog(&mut self, ctx: &Context) {
        if !self.view.replacements.open {
            return;
        }
        let a = self.accent();
        let d = &mut self.view.replacements;
        let mut run = None;
        let mut retry = false;
        let frame = egui::Frame::new()
            .fill(surface())
            .corner_radius(18.)
            .inner_margin(22)
            .stroke((1., divider()));
        let response = Modal::new(Id::new("replacements"))
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_width((ctx.screen_rect().width() - 90.).clamp(340., 630.));
                ui.set_max_height(ctx.screen_rect().height() - 80.);
                ui.horizontal(|ui| {
                    label(ui, "Заменить цензурированные треки", 20., true, ink());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if d.busy.is_none() && icon(ui, X, "Закрыть", ink_dim()) {
                            d.open = false
                        }
                    });
                });
                ui.add_space(6.);
                label(
                    ui,
                    if d.restoring {
                        "Отмена последней серии · весь аккаунт"
                    } else {
                        d.scope
                            .as_ref()
                            .map_or("Мне нравится и мои плейлисты", |(_, s)| s.as_str())
                    },
                    14.,
                    false,
                    ink_dim(),
                );
                ui.add_space(14.);
                if let Some(p) = &d.busy {
                    ctx.request_repaint_after(Duration::from_millis(120));
                    ui.horizontal(|ui| {
                        ui.spinner();
                        label(ui, p.text.lock().unwrap().clone(), 14., false, ink());
                    });
                    ui.add_space(10.);
                    if p.stop.load(Ordering::Relaxed) {
                        label(ui, "Останавливаем…", 13., false, ink_dim());
                    } else if pill(ui, "Остановить", false) {
                        p.stop.store(true, Ordering::Relaxed)
                    }
                    return;
                }
                if !d.message.is_empty() && !d.restoring {
                    ui.label(&d.message);
                }
                let h = (ctx.screen_rect().height() - 350.).clamp(130., 435.);
                ScrollArea::vertical()
                    .id_salt(d.restoring)
                    .max_height(h)
                    .show(ui, |ui| {
                        if d.restoring {
                            for name in &d.history {
                                ui.label(name);
                            }
                        } else {
                            for error in &d.preview.errors {
                                ui.colored_label(Color32::LIGHT_RED, error);
                            }
                            for (i, r) in d.preview.rows.iter_mut().enumerate() {
                                ui.push_id(i, |ui| row(ui, r, a, &mut d.allowed));
                            }
                        }
                    });
                ui.add_space(12.);
                if d.restoring {
                    label(
                        ui,
                        "Отмена вернёт состав списков. Загруженные файлы останутся у Яндекса.",
                        13.,
                        false,
                        ink_dim(),
                    );
                    ui.add_space(8.);
                    ui.horizontal(|ui| {
                        if btn(ui, "Вернуть исходные", 192., 38., a, accent_text(a), 14.).clicked()
                        {
                            run = Some(true)
                        }
                        if pill(ui, "Назад", false) {
                            d.restoring = false
                        }
                    });
                    return;
                }
                let rows = &mut d.preview.rows;
                let count = rows.iter().filter(|r| r.selected && r.ready()).count();
                let files = rows.iter().any(|r| r.selected && r.file.is_some());
                if files {
                    ui.checkbox(
                        &mut d.allowed,
                        "У меня есть право загрузить выбранные файлы в Яндекс Музыку",
                    );
                }
                if rows.iter().any(|r| r.kind.is_none()) {
                    label(
                        ui,
                        "В «Мне нравится» порядок треков определяет Яндекс.",
                        13.,
                        false,
                        ink_dim(),
                    );
                }
                ui.add_space(6.);
                ui.horizontal_wrapped(|ui| {
                    if !rows.is_empty() {
                        ui.add_enabled_ui(count > 0 && (!files || d.allowed), |ui| {
                            if btn(
                                ui,
                                &format!("Заменить · {count}"),
                                158.,
                                38.,
                                a,
                                accent_text(a),
                                14.,
                            )
                            .clicked()
                            {
                                run = Some(false)
                            }
                        });
                        let all = rows.iter().filter(|r| r.ready()).all(|r| r.selected);
                        if rows.iter().any(Row::ready)
                            && pill(
                                ui,
                                if all {
                                    "Снять выбор"
                                } else {
                                    "Выбрать все"
                                },
                                false,
                            )
                        {
                            for r in rows.iter_mut() {
                                r.selected = r.ready() && !all;
                            }
                        }
                    }
                    if !d.history.is_empty() && pill(ui, "Отменить замены", false) {
                        d.restoring = true
                    }
                    if pill(ui, "Искать заново", false) {
                        retry = true
                    }
                });
            });
        if response.should_close() && d.busy.is_none() {
            d.open = false
        }
        let scope = d.scope.clone();
        if retry {
            self.start_replacements(scope)
        }
        if let Some(restore) = run {
            self.run_replacements(restore)
        }
    }
}
fn row(ui: &mut Ui, r: &mut Row, a: Color32, allowed: &mut bool) {
    egui::Frame::new()
        .fill(surface_hover())
        .inner_margin(12)
        .corner_radius(10.)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add(
                Label::new(
                    RichText::new(r.caption())
                        .font(font(14., true))
                        .color(ink()),
                )
                .wrap(),
            );
            ui.add_space(5.);
            if let Some(t) = &r.candidate {
                let name = format!(
                    "{} — {} · {} · ID {}",
                    artist(t),
                    t.title,
                    t.album_title.as_deref().unwrap_or_default(),
                    t.id
                );
                ui.add_enabled_ui(r.ready(), |ui| {
                    ui.checkbox(&mut r.selected, RichText::new(name).color(a));
                });
            } else if r.blocked.is_empty() {
                ui.horizontal(|ui| {
                    if pill(ui, "Выбрать файл", false) {
                        if let Some(file) = rfd::FileDialog::new()
                            .add_filter("Аудио", &["mp3", "flac", "m4a", "ogg", "wav", "aac"])
                            .pick_file()
                        {
                            *allowed = false;
                            r.file = Some(file);
                            r.selected = true;
                        }
                    }
                    if let Some(path) = &r.file {
                        ui.checkbox(
                            &mut r.selected,
                            path.file_name().unwrap_or_default().to_string_lossy(),
                        );
                    } else {
                        label(ui, "Нет точного совпадения", 13., false, ink_dim());
                    }
                });
            }
            if !r.blocked.is_empty() {
                ui.colored_label(ink_dim(), &r.blocked);
            }
        });
    ui.add_space(7.);
}

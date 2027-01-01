use super::*;
use crate::updates::{installed, Branch, State, Update};

/// Release notes: the part of Markdown that GitHub releases really use.
#[derive(Debug, PartialEq)]
enum Line {
    Title(String),
    Item(String),
    Text(String),
    Gap,
}

fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    // [text](address) keeps the text.
    while let Some(start) = rest.find('[') {
        let tail = &rest[start..];
        match (tail.find("]("), tail.find(')')) {
            (Some(mid), Some(end)) if mid < end => {
                out += &rest[..start];
                out += &tail[1..mid];
                rest = &tail[end + 1..];
            }
            _ => break,
        }
    }
    out += rest;
    out.replace("**", "").replace("__", "").replace('`', "")
}

fn parse(notes: &str) -> Vec<Line> {
    let mut lines = vec![];
    for line in notes.lines().map(str::trim) {
        if line.is_empty() || line.starts_with("---") || line.starts_with("<!--") {
            if !matches!(lines.last(), None | Some(Line::Gap)) {
                lines.push(Line::Gap);
            }
        } else if line.starts_with('#') {
            lines.push(Line::Title(plain(line.trim_start_matches('#').trim())));
        } else if let Some(item) = ["- ", "* ", "• "].iter().find_map(|mark| line.strip_prefix(mark)) {
            lines.push(Line::Item(plain(item.trim())));
        } else {
            lines.push(Line::Text(plain(line)));
        }
    }
    lines
}

fn notes(ui: &mut Ui, text: &str) {
    ui.spacing_mut().item_spacing.y = 5.;
    let paragraph = |ui: &mut Ui, text: &str, color| {
        ui.add(Label::new(RichText::new(text).font(font(13., false)).color(color)).wrap());
    };
    for (i, line) in parse(text).iter().enumerate() {
        match line {
            Line::Gap => ui.add_space(3.),
            Line::Title(title) => {
                if i > 0 {
                    ui.add_space(5.);
                }
                label(ui, title.as_str(), 14., true, ink());
            }
            Line::Text(text) => paragraph(ui, text, ink_dim()),
            Line::Item(text) => {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 9.;
                    let (dot, _) = ui.allocate_exact_size(vec2(6., 17.), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 2.2, accent());
                    ui.vertical(|ui| paragraph(ui, text, blend(ink_dim(), ink(), 0.4)));
                });
            }
        }
    }
}

fn ago(checked: std::time::Instant) -> String {
    match checked.elapsed().as_secs() / 60 {
        0 => "проверено только что".into(),
        m @ 1..=59 => format!("проверено {m} мин назад"),
        m => format!("проверено {} ч назад", m / 60),
    }
}

impl App {
    fn branch_picker(&mut self, ui: &mut Ui) {
        let mut branch = self.prefs.updates.branch;
        settings::row(
            ui,
            "Канал",
            if branch == Branch::V2 { "v2: старый клиент на Tauri, ставится вручную." } else { "noweb: этот клиент, без браузера внутри." },
            |ui| {
                segments(ui, &mut branch, &[(Branch::Native, "noweb"), (Branch::V2, "v2")]);
            },
        );
        if branch != self.prefs.updates.branch {
            self.prefs.updates.branch = branch;
            self.prefs.updates.dismissed.clear();
            self.updates = State::default();
            self.save_prefs();
        }
    }

    pub(super) fn update_settings(&mut self, ui: &mut Ui) {
        let a = self.accent();
        self.update_status(ui);
        ui.add_space(10.);
        if let Some(release) = self.updates.release.clone() {
            settings::settings_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.;
                egui::Frame::new().inner_margin(8).show(ui, |ui| {
                    self.release_title(ui, &release, 18.);
                    ui.add_space(8.);
                    notes(ui, &release.notes);
                    ui.add_space(12.);
                    self.release_actions(ui, &release);
                });
            });
            ui.add_space(10.);
        }
        ui.add_enabled_ui(!self.updates.busy && !self.updates.ready, |ui| {
            let mut enabled = self.prefs.updates.automatic == Some(true);
            settings::row(ui, "Обновлять самому", "Новая версия скачается в фоне и включится после перезапуска.", |ui| {
                settings::switch(ui, &mut enabled, a)
            });
            if enabled != (self.prefs.updates.automatic == Some(true)) {
                self.prefs.updates.automatic = Some(enabled);
                self.save_prefs();
                if enabled {
                    self.updates.checked = None;
                }
            }
        });
        let previous = self.prefs.updates.notify;
        settings::row(ui, "Сообщать о новых версиях", "Небольшое уведомление внизу окна.", |ui| {
            settings::switch(ui, &mut self.prefs.updates.notify, a);
        });
        if previous != self.prefs.updates.notify {
            self.updates.checked = None;
            self.save_prefs();
        }
        ui.add_enabled_ui(!self.updates.busy && !self.updates.ready, |ui| self.branch_picker(ui));
    }

    /// What is installed and whether something newer exists.
    fn update_status(&mut self, ui: &mut Ui) {
        let (branch, version) = installed();
        let u = &self.updates;
        let (color, status) = if u.ready {
            (success(), u.message.clone())
        } else if u.failed {
            (danger(), u.message.clone())
        } else if u.busy {
            (ink_dim(), u.message.clone())
        } else if let Some(release) = &u.release {
            (accent(), format!("Доступна версия {}", release.version))
        } else if let Some(checked) = u.checked {
            (success(), format!("Последняя версия · {}", ago(checked)))
        } else {
            (ink_dim(), "Обновления ещё не проверялись".into())
        };
        let (busy, ready) = (u.busy, u.ready);
        settings::settings_card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_height(72.);
                ui.spacing_mut().item_spacing.x = 14.;
                ui.add_space(2.);
                ui.add(Image::new((self.logo.id(), Vec2::splat(56.))).corner_radius(14));
                let width = (ui.available_width() - 150.).max(80.);
                ui.allocate_ui_with_layout(vec2(width, 48.), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing.y = 5.;
                    ui.horizontal(|ui| {
                        label(ui, format!("mashiro {version}"), 18., true, ink());
                        tag(ui, branch.name(), ink_dim());
                    });
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.;
                        let (dot, _) = ui.allocate_exact_size(vec2(8., 16.), Sense::hover());
                        ui.painter().circle_filled(dot.center(), 3.5, color);
                        label(ui, status, 12.5, false, ink_dim());
                    });
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(6.);
                    if ready {
                        if primary(ui, "Перезапустить") {
                            self.restart();
                        }
                    } else if busy {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(34.), Sense::hover());
                        self.paint_loading_arc(ui, r.center(), 9., accent());
                    } else if secondary(ui, "Проверить") {
                        self.check_updates(true);
                    }
                });
            });
        });
    }

    fn release_title(&self, ui: &mut Ui, release: &Update, size: f32) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.;
            label(ui, format!("Что нового в {}", release.version), size, true, ink());
            if !release.compatible() {
                tag(ui, "ставится вручную", ink_dim());
            }
        });
    }

    fn release_actions(&mut self, ui: &mut Ui, release: &Update) {
        if self.updates.installing {
            let share = self.updates.progress.share();
            let text = match share {
                Some(share) if share < 1. => format!("Скачиваем · {:.0}%", share * 100.),
                Some(_) => "Проверяем и устанавливаем…".into(),
                None => "Скачиваем…".into(),
            };
            label(ui, text, 12.5, false, ink_dim());
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.), Sense::hover());
            ui.painter().rect_filled(r, 3., track());
            let done = Rect::from_min_size(r.min, vec2(r.width() * share.unwrap_or(0.), r.height()));
            ui.painter().rect_filled(done, 3., accent());
            ui.ctx().request_repaint_after(Duration::from_millis(80));
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.;
            if self.updates.ready {
                if primary(ui, "Перезапустить") {
                    self.restart();
                }
            } else if release.compatible() && !self.updates.busy && primary(ui, "Установить") {
                self.install_update();
            }
            if secondary(ui, "Открыть на GitHub") {
                let _ = webbrowser::open(&release.url());
            }
        });
        if self.updates.failed {
            ui.add_space(4.);
            error_text(ui, &self.updates.message);
        }
    }

    pub(super) fn update_dialog(&mut self, ctx: &Context) {
        let first = self.prefs.updates.automatic.is_none();
        if !first {
            self.check_updates(false);
            if !self.updates.show {
                return;
            }
        }
        let release = self.updates.release.clone();
        if !first && release.is_none() {
            self.updates.show = false;
            return;
        }
        let modal = Modal::new(Id::new(("updates", first)))
            .frame(dialog())
            .show(ctx, |ui| {
                ui.set_width((ctx.screen_rect().width() - 72.).clamp(260., 460.));
                match release.filter(|_| !first) {
                    Some(release) => self.release_dialog(ui, ctx, release),
                    None => {
                        self.first_choice(ui);
                        false
                    }
                }
            });
        if !first && (modal.inner || modal.should_close()) {
            if let Some(release) = &self.updates.release {
                self.prefs.updates.dismissed = release.tag.clone();
            }
            self.updates.show = false;
            self.save_prefs();
        }
    }

    fn first_choice(&mut self, ui: &mut Ui) {
        ui.add(Image::new((self.logo.id(), Vec2::splat(48.))).corner_radius(12));
        ui.add_space(14.);
        label(ui, "Обновлять mashiro автоматически?", 20., true, ink());
        ui.add_space(8.);
        note(ui, "Новые версии будут скачиваться в фоне и включаться после перезапуска. Если отказаться, появится только уведомление с описанием версии.");
        ui.add_space(16.);
        self.branch_picker(ui);
        ui.add_space(14.);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.;
            let choice = if primary(ui, "Обновлять") {
                Some(true)
            } else if secondary(ui, "Только сообщать") {
                Some(false)
            } else {
                None
            };
            if choice.is_some() {
                self.prefs.updates.automatic = choice;
                self.prefs.updates.notify = true;
                self.save_prefs();
                ui.ctx().request_repaint();
            }
        });
    }

    /// Returns true when the dialog should close.
    fn release_dialog(&mut self, ui: &mut Ui, ctx: &Context, release: Update) -> bool {
        let mut close = false;
        ui.horizontal(|ui| {
            let width = ui.available_width() - 40.;
            ui.allocate_ui_with_layout(vec2(width, 30.), Layout::left_to_right(Align::Center), |ui| {
                ui.set_width(width);
                self.release_title(ui, &release, 20.);
            });
            close = icon(ui, X, "Закрыть", ink_dim());
        });
        label(ui, format!("Сейчас установлена {}", installed().1), 12.5, false, ink_dim());
        ui.add_space(14.);
        ScrollArea::vertical()
            .id_salt(&release.tag)
            .max_height((ctx.screen_rect().height() - 300.).clamp(80., 320.))
            .show(ui, |ui| {
                ui.set_width(ui.available_width() - 10.);
                notes(ui, &release.notes);
            });
        ui.add_space(18.);
        self.release_actions(ui, &release);
        close
    }
}

fn tag(ui: &mut Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(raised())
        .corner_radius(7)
        .inner_margin(Margin::symmetric(7, 2))
        .show(ui, |ui| label(ui, text, 11., false, color));
}

#[test]
fn release_notes_lose_the_markup() {
    use Line::*;
    let s = |s: &str| s.to_string();
    assert_eq!(
        parse("## Что **нового**\r\n\r\n\r\n- Быстрее `wave`, см. [сайт](https://a.b)\n---\nПока [всё]"),
        [Title(s("Что нового")), Gap, Item(s("Быстрее wave, см. сайт")), Gap, Text(s("Пока [всё]"))]
    );
}

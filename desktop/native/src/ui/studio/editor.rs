use super::{
    actions::{Action, Replacement, Slot},
    tabs::{action_button, options},
    *,
};
impl App {
    pub(crate) fn studio_editor(&mut self, ui: &mut Ui) {
        let mut action = None;
        let muted = self.player.muted;
        let mut changed = false;
        let p = &mut self.prefs;
        let state = &mut self.studio;
        let a = rgb(p.accent);
        let width = ui.available_width().min(1140.);
        let pad = (ui.available_width() - width) / 2.;
        ui.horizontal_wrapped(|ui| {
            if action_button(ui, ARROW_LEFT, 38.)
                .on_hover_text("К оформлению")
                .clicked()
            {
                state.editing = false;
            }
            ui.add_space(6.);
            label(ui, "Конструктор темы", 22., true, ink());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_enabled_ui(!state.busy, |ui| {
                    if p.theme == "custom"
                        && btn(ui, "Экспорт JSON", 132., 36., a, accent_text(a), 14.).clicked()
                    {
                        action = Some(Action::Export)
                    }
                    if p.theme == "custom" && action_button(ui, "Импорт JSON", 128.).clicked()
                    {
                        action = Some(Action::Import)
                    }
                    if action_button(ui, BOOK_OPEN, 38.)
                        .on_hover_text("Документация")
                        .clicked()
                    {
                        ui.ctx()
                            .data_mut(|d| d.insert_temp(Id::new("theme-help"), true));
                    }
                });
            });
        });
        ui.add_space(14.);
        line(ui);
        ui.add_space(16.);
        let spectrum = std::array::from_fn(|i| {
            if p.motion {
                f32::from_bits(self.meter.spectrum[i].load(std::sync::atomic::Ordering::Relaxed))
            } else {
                0.
            }
        });
        let wide = width >= 824.;
        let h = ui.available_height();
        let left = (width * 0.43).min(480.).min(width - 520.);
        let mut pane = |ui: &mut Ui| {
            if wide {
                ui.add_space(pad);
            }
            ui.vertical(|ui| {
                ui.set_width(if wide { left } else { width });
                let height = if wide { h } else { 340. };
                use arrange::Target;
                let target = match (state.tab, state.asset_focus) {
                    (1, Some(Slot::Logo)) => Some(Target::Sidebar),
                    (1, Some(Slot::Search)) => Some(Target::Header),
                    (3, _) => state.panel,
                    _ => None,
                };
                if let Some(panel @ (Target::Sidebar | Target::Header)) =
                    target.filter(|_| p.theme == "custom")
                {
                    super::panel_sample::show(ui, p, state, panel, self.logo.id(), height);
                } else {
                    super::sample::show(ui, p, state, &spectrum, muted, height);
                }
            });
            ui.add_space(if wide { 36. } else { 16. });
            ui.vertical(|ui| {
                ui.set_width(if wide { width - left - 48. } else { width });
                if p.theme != "custom" {
                    ui.add_space(18.);
                    label(ui, "С чего начать?", 23., true, ink());
                    ui.add_space(16.);
                    ui.add_enabled_ui(!state.busy, |ui| {
                        for (icon, title, detail) in [
                            (PENCIL, "Редактировать свою", p.design_name.as_str()),
                            (
                                PLUS,
                                "Создать на основе текущей",
                                "Скопировать палитру и оформление",
                            ),
                            (
                                FOLDER_OPEN,
                                "Импортировать JSON",
                                "Открыть тему с компьютера",
                            ),
                        ] {
                            let (r, response) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 74.),
                                Sense::click(),
                            );
                            let hover = response.hovered() || response.has_focus();
                            ui.painter().rect_filled(
                                r,
                                14.,
                                if hover { surface_hover() } else { surface() },
                            );
                            ui.painter().text(
                                r.left_center() + vec2(30., 0.),
                                Align2::CENTER_CENTER,
                                icon,
                                font(20., false),
                                a,
                            );
                            ui.painter().text(
                                r.left_center() + vec2(60., -11.),
                                Align2::LEFT_CENTER,
                                title,
                                font(16., true),
                                ink(),
                            );
                            let galley = ui.painter().layout(
                                detail.into(),
                                font(13., false),
                                ink_dim(),
                                f32::INFINITY,
                            );
                            ui.painter()
                                .with_clip_rect(r.shrink2(vec2(48., 0.)).intersect(ui.clip_rect()))
                                .galley(r.left_center() + vec2(60., 4.), galley, ink_dim());
                            ui.painter().text(
                                r.right_center() - vec2(24., 0.),
                                Align2::CENTER_CENTER,
                                CARET_RIGHT,
                                font(16., false),
                                ink_dim(),
                            );
                            if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                match icon {
                                    PENCIL => {
                                        p.theme = "custom".into();
                                        changed = true;
                                    }
                                    PLUS => state.pending = Some(Replacement::Create),
                                    _ => action = Some(Action::Import),
                                }
                            }
                            ui.add_space(7.);
                        }
                    });
                    return;
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.;
                    let w = ui.available_width() - 19.;
                    for (i, (title, part)) in [
                        ("Основное", 0.24),
                        ("Изображения", 0.32),
                        ("Плеер", 0.20),
                        ("Панели", 0.24),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let active = state.tab == i;
                        let response = btn(
                            ui,
                            title,
                            w * part,
                            36.,
                            if active {
                                blend(surface(), a, 0.19)
                            } else {
                                surface()
                            },
                            if active { ink() } else { ink_dim() },
                            14.,
                        );
                        if response.clicked() {
                            state.tab = i;
                        }
                        if active {
                            let r = response.rect.shrink2(vec2(13., 0.));
                            ui.painter().line_segment(
                                [r.left_bottom(), r.right_bottom()],
                                Stroke::new(2_f32, a),
                            );
                        }
                    }
                });
                ui.add_space(16.);
                ui.add_enabled_ui(!state.busy, |ui| {
                    if wide {
                        ScrollArea::vertical()
                            .id_salt((
                                "studio-options",
                                state.tab,
                                if state.tab == 3 { state.panel } else { None },
                            ))
                            .max_height(ui.available_height())
                            .show(ui, |ui| {
                                changed |= options(ui, p, state, &mut action);
                            });
                    } else {
                        changed |= options(ui, p, state, &mut action);
                    }
                });
            });
        };
        if wide {
            ui.horizontal_top(&mut pane);
        } else {
            ScrollArea::vertical()
                .id_salt("studio-narrow")
                .show(ui, &mut pane);
        }
        let help = Id::new("theme-help");
        let mut open = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(help))
            .unwrap_or_default();
        if open {
            Window::new("Темы mashiro")
                .open(&mut open)
                .default_width(560.)
                .vscroll(true)
                .show(ui.ctx(), |ui| {
                    for line in include_str!("../../../../../docs/themes.md").lines() {
                        if line.starts_with('#') {
                            ui.heading(line.trim_start_matches('#').trim());
                        } else {
                            ui.label(line);
                        }
                    }
                });
            ui.ctx().data_mut(|d| d.insert_temp(help, open));
        }
        if let Some(proposal) = &state.pending {
            let mut accept = false;
            let mut cancel = false;
            let modal = egui::Modal::new(Id::new("studio-replace"))
                .frame(
                    egui::Frame::window(&ui.style())
                        .inner_margin(22)
                        .corner_radius(18),
                )
                .show(ui.ctx(), |ui| {
                    ui.set_width(385.);
                    label(ui, "Заменить свою тему?", 20., true, ink());
                    ui.add_space(12.);
                    let source = match proposal {
                        Replacement::Create => "оформление текущей темы".to_string(),
                        Replacement::Import(doc) => format!("тема «{}» из файла", doc.name),
                    };
                    ui.label(format!(
                        "Текущая тема «{}» будет заменена. Новый вариант — {source}.",
                        p.design_name
                    ));
                    ui.add_space(16.);
                    ui.horizontal(|ui| {
                        cancel = action_button(ui, "Отмена", 114.).clicked();
                        accept = btn(ui, "Заменить", 130., 36., a, accent_text(a), 14.).clicked();
                    });
                });
            if accept {
                if let Some(proposal) = state.pending.take() {
                    proposal.apply(p, state);
                    changed = true;
                }
            } else if cancel || modal.should_close() {
                state.pending = None;
            }
        }
        if changed {
            ui.ctx().request_repaint();
        }
        if state
            .edits
            .flush(changed, ui.input(|i| i.pointer.any_down()) && state.editing)
        {
            if let Err(error) = self.try_save_prefs() {
                self.studio.message = error;
            }
        }
        if let Some(action) = action {
            self.studio_file(action);
        }
    }
}

#[derive(Default)]
pub(super) struct Edits(bool);
impl Edits {
    fn flush(&mut self, changed: bool, dragging: bool) -> bool {
        self.0 |= changed;
        !dragging && std::mem::take(&mut self.0)
    }
}
#[test]
fn drag_writes_once_even_when_release_has_no_change() {
    let mut edits = Edits::default();
    for _ in 0..60 {
        assert!(!edits.flush(true, true));
    }
    assert!(edits.flush(false, false));
    assert!(!edits.flush(false, false));
    assert!(edits.flush(true, false));
}

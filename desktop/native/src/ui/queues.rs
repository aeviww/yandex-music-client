use super::*;

pub(super) fn device_queues_popup_id() -> Id {
    Id::new("device-queues")
}

impl App {
    pub(super) fn device_queue_menu(&mut self, ui: &mut Ui) {
        let button = btn(ui, HARD_DRIVES, 30., 30., Color32::TRANSPARENT, ink_dim(), 17.);
        button.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "Очереди устройств"));
        let id = device_queues_popup_id();
        let button = button.on_hover_text("Очереди устройств");
        if button.clicked() {
            ui.memory_mut(|memory| memory.toggle_popup(id));
            if ui.memory(|memory| memory.is_popup_open(id)) {
                self.load_device_queues();
            }
        }
        egui::popup::popup_below_widget(
            ui,
            id,
            &button,
            egui::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.set_width(268.);
                let state = &self.view.queues;
                let mut refresh = false;
                ui.horizontal(|ui| {
                    label(ui, "Очереди устройств", 14., true, ink());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        refresh = ui
                            .add_enabled(!state.loading, Button::new("Обновить"))
                            .clicked();
                    });
                });
                line(ui);
                if state.loading {
                    ui.label(RichText::new("Загрузка…").color(ink_dim()));
                }
                if let Some(error) = &state.error {
                    ui.add(Label::new(RichText::new(error).color(danger())).wrap());
                }
                let mut select = None;
                if let Some(queues) = &state.list {
                    if queues.is_empty() && !state.loading && state.error.is_none() {
                        ui.label(RichText::new("Нет сохранённых очередей").color(ink_dim()));
                    }
                    ScrollArea::vertical().max_height(240.).show(ui, |ui| {
                        for (index, queue) in queues.iter().enumerate() {
                            ui.push_id(index, |ui| {
                                let title = queue
                                    .context
                                    .as_ref()
                                    .and_then(|context| context.description.as_deref())
                                    .filter(|title| !title.trim().is_empty())
                                    .unwrap_or("Очередь");
                                let date = chrono::DateTime::parse_from_rfc3339(&queue.modified)
                                    .ok()
                                    .map(|date| {
                                        date.with_timezone(&chrono::Local)
                                            .format("%d.%m.%Y %H:%M")
                                            .to_string()
                                    });
                                let caption = match date {
                                    Some(date) => format!("{title}\n{date}"),
                                    None => title.to_owned(),
                                };
                                let row = Button::new(caption)
                                    .truncate()
                                    .min_size(vec2(ui.available_width(), 40.));
                                if ui
                                    .add_enabled(!state.loading, row)
                                    .on_hover_text(title)
                                    .clicked()
                                {
                                    select = Some(queue.id.clone());
                                }
                            });
                        }
                    });
                }
                if let Some(queue) = &state.selected {
                    let track = &queue.tracks[queue.index];
                    line(ui);
                    ui.add(Label::new(&track.title).truncate())
                        .on_hover_text(&track.title);
                    let caption =
                        format!("Продолжить · {} из {}", queue.index + 1, queue.tracks.len());
                    if ui
                        .button(RichText::new(caption).color(self.accent()))
                        .clicked()
                    {
                        self.play_device_queue();
                        ui.memory_mut(|memory| memory.close_popup());
                    }
                }
                if refresh {
                    self.load_device_queues();
                } else if let Some(id) = select {
                    self.select_device_queue(id);
                }
            },
        );
    }
}

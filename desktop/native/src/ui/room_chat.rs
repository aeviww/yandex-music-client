use super::*;
use crate::together::{chat::TEXT_LIMIT, RoomInfo, CHAT_NOTICE};

const WIDTH: f32 = 320.;
const HEIGHT: f32 = 300.;

pub(super) fn chat_title(room: &RoomInfo, unread: usize) -> Option<String> {
    room.chat_readers?;
    Some(if unread == 0 { "Чат".into() } else { format!("Чат · {unread}") })
}

impl App {
    pub(super) fn toggle_chat(&mut self) {
        self.together.chat.open ^= true;
    }

    pub(super) fn room_chat(&mut self, ctx: &Context) {
        if self.together.chat.open || !self.together.active() {
            self.drop_notice(CHAT_NOTICE);
        }
        if self.login || self.view.full_size.is_some() || !self.together.chat.open {
            return;
        }
        let Some(room) = self.together.room().filter(|room| room.connected) else { return };
        let Some(readers) = room.chat_readers else {
            self.together.chat.open = false;
            return;
        };
        self.together.chat.unread = 0;
        let screen = ctx.screen_rect();
        let bottom = self.prefs.design().layout.player.height.map_or(self.prefs.player_height, f32::from) + 12.;
        let height = HEIGHT.min(screen.height() - bottom - 180.).max(120.);
        let (mut close, mut send) = (false, false);
        Area::new(Id::new("room-chat"))
            .order(Order::Foreground)
            .default_pos(pos2(screen.right() - WIDTH - 36., screen.bottom() - bottom - height - 168.))
            .default_width(WIDTH + 26.)
            .movable(true)
            .constrain(true)
            .show(ctx, |ui| {
                ui.style_mut().interaction.selectable_labels = false;
                egui::Frame::new()
                    .fill(surface())
                    .stroke(Stroke::new(1_f32, divider()))
                    .corner_radius(studio::corners().cards)
                    .shadow(shadow())
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.set_width(WIDTH);
                        ui.horizontal(|ui| {
                            label(ui, "Чат комнаты", 15., true, ink());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                close = icon(ui, X, "Закрыть чат", ink_dim());
                                let notices = self.prefs.together.chat_notices;
                                let (glyph, tip) = if notices {
                                    (SPEAKER_HIGH, "Уведомления включены. Нажми, чтобы выключить")
                                } else {
                                    (SPEAKER_SLASH, "Уведомления выключены. Нажми, чтобы включить")
                                };
                                if icon(ui, glyph, tip, ink_dim()) {
                                    self.prefs.together.chat_notices = !notices;
                                    self.save_prefs();
                                }
                            });
                        });
                        note(ui, "Видят только участники с аккаунтом mashiro. Сообщения зашифрованы и не сохраняются.");
                        ui.add_space(6.);
                        line(ui);
                        ui.add_space(6.);
                        ScrollArea::vertical()
                            .id_salt("room-chat-lines")
                            .max_height(height)
                            .min_scrolled_height(height)
                            .auto_shrink([false, false])
                            .stick_to_bottom(true)
                            .show(ui, |ui| self.chat_lines(ui));
                        ui.add_space(8.);
                        send = self.chat_input(ui, readers);
                    });
            });
        if send {
            self.send_chat();
        }
        if close {
            self.together.chat.open = false;
        }
    }

    fn chat_lines(&mut self, ui: &mut Ui) {
        let accent = self.accent();
        let lines = std::mem::take(&mut self.together.chat.lines);
        if lines.is_empty() {
            note(ui, "Пока тихо. Напиши первым.");
        }
        for message in &lines {
            ui.horizontal_top(|ui| {
                let (avatar, _) = ui.allocate_exact_size(Vec2::splat(26.), Sense::hover());
                self.paint_avatar(ui, avatar, message.avatar.as_deref(), &message.name);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.;
                        label(ui, &message.time, 11., false, ink_muted());
                        label(ui, &message.name, 12.5, true, if message.own { accent } else { ink() });
                    });
                    ui.add(Label::new(RichText::new(&message.text).font(font(13., false)).color(ink())).wrap().selectable(true));
                });
            });
            ui.add_space(4.);
        }
        self.together.chat.lines = lines;
    }

    fn chat_input(&mut self, ui: &mut Ui, readers: usize) -> bool {
        if readers == 0 {
            note(ui, "Сейчас в комнате нет других участников с чатом.");
            return false;
        }
        let mut send = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.;
            let width = ui.available_width() - 42.;
            let draft = &mut self.together.chat.draft;
            let response = input(ui, draft, "Сообщение", vec2(width, 36.), false);
            if draft.chars().count() > TEXT_LIMIT {
                *draft = draft.chars().take(TEXT_LIMIT).collect();
            }
            if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                send = true;
                response.request_focus();
            }
            send |= icon(ui, ARROW_RIGHT, "Отправить", ink());
        });
        send
    }
}

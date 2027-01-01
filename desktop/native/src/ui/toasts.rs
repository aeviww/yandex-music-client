use super::*;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Tone {
    Info,
    Good,
    Bad,
}

type Action = Box<dyn FnOnce(&mut App) + Send>;

struct Notice {
    key: u64,
    tone: Tone,
    title: String,
    text: String,
    action: Option<(&'static str, Action)>,
    until: Instant,
}

/// Short messages over the page: what happened and, where it helps, one thing to do about it.
#[derive(Default)]
pub(crate) struct Notices {
    list: Vec<Notice>,
    next: u64,
    /// The error on screen and when it goes away; `None` once it has been shown.
    error: (String, Option<Instant>),
}

const LIMIT: usize = 4;
const WIDTH: f32 = 372.;

struct Card<'a> {
    id: Id,
    tone: Tone,
    glyph: &'a str,
    title: &'a str,
    text: &'a str,
    action: Option<&'a str>,
    /// Share of the time left; draws a line that runs out.
    left: Option<f32>,
}

#[derive(Default)]
struct Answer {
    act: bool,
    close: bool,
    hovered: bool,
}

impl Card<'_> {
    /// Paints the card above `bottom` and returns its height with the gap.
    fn show(&self, ctx: &Context, bottom: Pos2, motion: bool, answer: &mut Answer) -> f32 {
        let shown = if motion {
            ctx.animate_bool_with_time_and_easing(self.id, true, 0.22, egui::emath::easing::cubic_out)
        } else {
            1.
        };
        let tint = match self.tone {
            Tone::Info => accent(),
            Tone::Good => success(),
            Tone::Bad => danger(),
        };
        let width = WIDTH.min(ctx.screen_rect().width() - 16.);
        // Neighbours slide to their new place when a card leaves the stack.
        let y = if motion { ctx.animate_value_with_time(self.id.with("y"), bottom.y, 0.16) } else { bottom.y };
        let area = Area::new(self.id)
            .order(Order::Foreground)
            .pivot(Align2::CENTER_BOTTOM)
            .fixed_pos(pos2(bottom.x, y + (1. - shown) * 14.))
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.multiply_opacity(shown);
                let frame = egui::Frame::new()
                    .fill(blend(surface(), raised(), 0.55))
                    .stroke(Stroke::new(1_f32, divider()))
                    .corner_radius(studio::corners().cards.clamp(6, 16))
                    .shadow(shadow())
                    .inner_margin(Margin { left: 10, right: 8, top: 9, bottom: 9 })
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.;
                            let (tile, _) = ui.allocate_exact_size(Vec2::splat(30.), Sense::hover());
                            ui.painter().rect_filled(tile, 9., tint.gamma_multiply(0.18));
                            ui.painter().text(tile.center(), Align2::CENTER_CENTER, self.glyph, font(16., false), tint);
                            let button = self.action.map_or(0., |name| {
                                ui.painter().layout_no_wrap(name.into(), font(12.5, true), ink()).size().x + 24. + 10.
                            });
                            let copy = (ui.available_width() - button - 26. - 10.).max(60.);
                            let lay = |text: &str, size: f32, heavy: bool, color: Color32, rows: usize| {
                                let mut job = egui::text::LayoutJob::simple(text.to_owned(), font(size, heavy), color, copy);
                                job.wrap.max_rows = rows;
                                ui.painter().layout_job(job)
                            };
                            let title = lay(self.title, 13., true, ink(), 2);
                            let text = (!self.text.is_empty()).then(|| lay(self.text, 12., false, ink_dim(), 3));
                            let height = title.size().y + text.as_ref().map_or(0., |t| t.size().y + 1.);
                            let (r, response) = ui.allocate_exact_size(vec2(copy, height.max(30.)), Sense::hover());
                            response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, format!("{} {}", self.title, self.text)));
                            let top = pos2(r.left(), r.center().y - height / 2.);
                            let below = top + vec2(0., title.size().y + 1.);
                            ui.painter().galley(top, title, ink());
                            if let Some(text) = text {
                                ui.painter().galley(below, text, ink_dim());
                            }
                            if let Some(name) = self.action {
                                answer.act = btn(ui, name, button - 10., 28., tint.gamma_multiply(0.16), tint, 12.5).clicked();
                            }
                            let close = btn(ui, X, 26., 26., Color32::TRANSPARENT, ink_dim(), 12.);
                            close.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "Скрыть"));
                            answer.close = close.clicked();
                        });
                    });
                if let Some(left) = self.left.filter(|_| motion) {
                    let r = frame.response.rect.shrink2(vec2(12., 0.));
                    let rail = Rect::from_min_size(pos2(r.left(), r.bottom() - 3.), vec2(r.width() * left.clamp(0., 1.), 2.));
                    ui.painter().rect_filled(rail, 1., tint.gamma_multiply(0.75));
                }
            });
        answer.hovered = area.response.contains_pointer();
        area.response.rect.height() + 8.
    }
}

/// «Не удалось сохранить · нет сети» reads better as a title with a detail.
fn split(text: &str) -> (&str, &str) {
    let text = text.trim();
    for mark in [" · ", ". ", ": "] {
        if let Some((title, rest)) = text.split_once(mark) {
            if !rest.trim().is_empty() && title.chars().count() >= 8 {
                return (title, rest.trim());
            }
        }
    }
    (text, "")
}

impl App {
    pub(crate) fn notify(&mut self, tone: Tone, title: impl Into<String>, text: impl Into<String>) {
        self.notify_with(tone, title, text, None);
    }

    pub(crate) fn notify_with(
        &mut self,
        tone: Tone,
        title: impl Into<String>,
        text: impl Into<String>,
        action: Option<(&'static str, Action)>,
    ) {
        let (title, text) = (title.into(), text.into());
        let notices = &mut self.view.notices;
        notices.list.retain(|n| n.title != title);
        if notices.list.len() >= LIMIT {
            notices.list.remove(0);
        }
        notices.next += 1;
        let life = Duration::from_secs(if action.is_some() { 12 } else { 5 });
        notices.list.push(Notice { key: notices.next, tone, title, text, action, until: Instant::now() + life });
        self.ctx.request_repaint();
    }

    pub(super) fn drop_notice(&mut self, title: &str) {
        self.view.notices.list.retain(|notice| notice.title != title);
    }

    pub(super) fn toasts(&mut self, ctx: &Context) {
        let now = Instant::now();
        self.send_due_actions(now);
        let motion = self.prefs.motion;
        let mini = self.view.full_size.is_some();
        // The panels are already laid out, so this is the page without the player and the sidebar.
        let page = if mini { ctx.screen_rect() } else { ctx.available_rect().intersect(ctx.screen_rect()) };
        let page = if page.width() < 200. || page.height() < 60. { ctx.screen_rect() } else { page };
        let mut at = pos2(page.center().x, page.bottom() - if mini { 6. } else { 14. });
        let room = |at: Pos2| at.y - 50. > ctx.screen_rect().top() || !mini;

        let mut decision = None;
        for (i, action) in self.view.pending_actions.iter().enumerate().rev() {
            if !room(at) { break; }
            let left = action.deadline.saturating_duration_since(now);
            let mut answer = Answer::default();
            at.y -= Card {
                id: Id::new(("undo", action.key)),
                tone: Tone::Info,
                glyph: CHECK,
                title: &action.label,
                text: "",
                action: Some("Отменить"),
                left: Some(left.as_secs_f32() / undo::DELAY.as_secs_f32()),
            }
            .show(ctx, at, motion, &mut answer);
            if answer.act || answer.close {
                decision = Some((i, answer.close));
            }
            ctx.request_repaint_after(if motion { left.min(Duration::from_millis(33)) } else { left });
        }
        if let Some((i, send)) = decision {
            self.finish_action(i, send);
        }

        self.error_toast(ctx, now, mini, motion, &mut at);

        let mut act = None;
        let mut hidden = vec![];
        for notice in self.view.notices.list.iter_mut().rev() {
            if mini { break; }
            let mut answer = Answer::default();
            at.y -= Card {
                id: Id::new(("notice", notice.key)),
                tone: notice.tone,
                glyph: match notice.tone { Tone::Info => INFO, Tone::Good => CHECK, Tone::Bad => X },
                title: &notice.title,
                text: &notice.text,
                action: notice.action.as_ref().map(|(name, _)| *name),
                left: None,
            }
            .show(ctx, at, motion, &mut answer);
            if answer.hovered {
                notice.until = notice.until.max(now + Duration::from_secs(3));
            }
            if answer.act {
                act = Some(notice.key);
            }
            if answer.close || notice.until <= now {
                hidden.push(notice.key);
            }
            ctx.request_repaint_after(notice.until.saturating_duration_since(now));
        }
        let list = &mut self.view.notices.list;
        if let Some(i) = act.and_then(|key| list.iter().position(|n| n.key == key)) {
            if let Some((_, run)) = list.remove(i).action {
                run(self);
            }
            ctx.request_repaint();
        }
        self.view.notices.list.retain(|n| !hidden.contains(&n.key));
    }

    fn error_toast(&mut self, ctx: &Context, now: Instant, mini: bool, motion: bool, at: &mut Pos2) {
        // These screens show the error next to the thing that failed.
        let inline = self.login || self.view.create || self.page == Page::Lyrics || self.catalog_dialog_open();
        if self.error.is_empty() || inline || self.page_failed() {
            self.view.notices.error = Default::default();
            return;
        }
        if self.view.notices.error.0 != self.error {
            self.view.notices.error = (self.error.clone(), Some(now + Duration::from_secs(8)));
        }
        let Some(until) = self.view.notices.error.1 else { return };
        let mut answer = Answer::default();
        if !mini {
            let (title, text) = split(&self.error);
            at.y -= Card {
                id: Id::new(("error", &self.error)),
                tone: Tone::Bad,
                glyph: INFO,
                title,
                text,
                action: None,
                left: None,
            }
            .show(ctx, *at, motion, &mut answer);
        }
        if answer.hovered {
            self.view.notices.error.1 = Some(until.max(now + Duration::from_secs(3)));
        }
        if answer.close || until <= now {
            self.view.notices.error.1 = None;
            // An empty page keeps the reason and offers to try again.
            if !self.page_failed() {
                self.error.clear();
            }
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(until - now);
        }
    }

    /// The page has nothing to show because its request failed.
    pub(super) fn page_failed(&self) -> bool {
        let c = &self.content;
        !self.error.is_empty() && !self.loading && c.tracks.is_empty() && c.albums.is_empty()
            && matches!(self.page, Page::Playlist(..) | Page::Album(_) | Page::Liked | Page::Disliked
                | Page::Artist(_) | Page::ArtistTracks(_) | Page::ArtistAlbums(_) | Page::Search | Page::Wave)
    }

    pub(super) fn failed_page(&mut self, ui: &mut Ui) {
        ui.add_space(70.);
        ui.vertical_centered(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(56.), Sense::hover());
            ui.painter().circle_filled(r.center(), 28., raised());
            ui.painter().text(r.center(), Align2::CENTER_CENTER, MUSIC_NOTES_SIMPLE, font(24., false), ink_dim());
            ui.add_space(12.);
            label(ui, "Не получилось загрузить", 17., true, ink());
            ui.add_space(4.);
            ui.scope(|ui| {
                ui.set_max_width(380.);
                ui.add(Label::new(RichText::new(&self.error).font(font(12.5, false)).color(ink_dim())).wrap());
            });
            ui.add_space(14.);
            if secondary(ui, "Повторить") {
                let (page, title) = (self.page.clone(), self.content.title.clone());
                self.load(page, &title);
            }
        });
    }
}

#[test]
fn errors_split_into_title_and_detail() {
    assert_eq!(split("Не удалось сохранить · нет сети"), ("Не удалось сохранить", "нет сети"));
    assert_eq!(split("Ошибка: 500"), ("Ошибка: 500", ""));
    assert_eq!(split("Трек недоступен"), ("Трек недоступен", ""));
}

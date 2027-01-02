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
const WIDTH: f32 = 380.;
const MIN_WIDTH: f32 = 334.;
const GAP: f32 = 9.;
const PAD_X: f32 = 11.;
const PAD_Y: f32 = 9.;
const GLYPH: f32 = 18.;
const COVER: f32 = 30.;
const CONTROL: f32 = 28.;

struct Card<'a> {
    id: Id,
    tone: Tone,
    glyph: &'a str,
    artwork: Option<ArtworkPreview>,
    title: &'a str,
    text: &'a str,
    action: Option<&'a str>,
    left: Option<f32>,
}

#[derive(Clone, Copy)]
struct ArtworkPreview {
    image: Option<TextureId>,
    round: bool,
}

impl ArtworkPreview {
    fn for_undo(artwork: &undo::Artwork, image: Option<TextureId>) -> (Self, &'static str) {
        let (glyph, round) = match artwork {
            undo::Artwork::Track(..) => (MUSIC_NOTES_SIMPLE, false),
            undo::Artwork::Artist(..) => (USER, true),
            undo::Artwork::Playlist(..) => (PLAYLIST, false),
            undo::Artwork::Wave(_) => (WAVE_SINE, false),
            #[cfg(test)]
            undo::Artwork::Generic => (INFO, false),
        };
        (Self { image, round }, glyph)
    }

    fn paint(self, ui: &Ui, rect: Rect, glyph: &str, tint: Color32) {
        let radius = if self.round { rect.width() / 2. } else { 5. };
        if let Some(id) = self.image {
            Image::new((id, rect.size()))
                .corner_radius(radius)
                .paint_at(ui, rect);
        } else {
            ui.painter()
                .rect_filled(rect, radius, blend(toast_fill(), raised(), 0.75));
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                glyph,
                font(16., false),
                tint,
            );
        }
    }
}

#[derive(Default)]
struct Answer {
    act: bool,
    close: bool,
    hovered: bool,
}

struct Measured {
    size: Vec2,
    title: std::sync::Arc<egui::Galley>,
    text: Option<std::sync::Arc<egui::Galley>>,
    copy: f32,
    action: f32,
    inline: bool,
    row: f32,
}

fn toast_fill() -> Color32 {
    blend(surface(), raised(), 0.30)
}

fn toast_ink(color: Color32) -> Color32 {
    let fill = toast_fill();
    let safe = if contrast(ink(), fill) >= 4.5 {
        ink()
    } else if contrast(Color32::WHITE, fill) > contrast(Color32::BLACK, fill) {
        Color32::WHITE
    } else {
        Color32::BLACK
    };
    (0..=10)
        .map(|step| blend(color, safe, step as f32 * 0.10))
        .find(|color| contrast(*color, fill) >= 4.5)
        .unwrap_or(safe)
}

fn compact_button(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    glyph: &str,
    description: &str,
    color: Color32,
    heavy: bool,
) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, description));
    if response.hovered() || response.is_pointer_button_down_on() {
        ui.painter()
            .rect_filled(rect, 5., blend(toast_fill(), ink(), 0.075));
    }
    if response.has_focus() {
        ui.painter()
            .rect_stroke(rect, 5., Stroke::new(1.0_f32, color), StrokeKind::Inside);
    }
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        glyph,
        font(if heavy { 13.5 } else { 13. }, heavy),
        color,
    );
    response.on_hover_cursor(CursorIcon::PointingHand)
}

fn quiet_border() -> Color32 {
    blend(divider(), toast_fill(), 0.24)
}

fn paint_frame(ui: &Ui, rect: Rect) {
    ui.painter().rect(
        rect,
        studio::corners().cards.clamp(6, 12),
        toast_fill(),
        Stroke::new(1.0_f32, quiet_border()),
        StrokeKind::Inside,
    );
}

/// Use the rounded card's silhouette as the progress shape, and clip it to a
/// thin strip at the very bottom. This fills the complete width without
/// spilling square corners outside the alert.
fn paint_expiry(ui: &Ui, rect: Rect, fraction: f32, tint: Color32) {
    let rail = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.), rect.right_bottom());
    let radius = studio::corners().cards.clamp(6, 12);
    ui.painter()
        .with_clip_rect(rail)
        .rect_filled(rect, radius, blend(toast_fill(), ink(), 0.13));
    let progress = rect.width() * fraction.clamp(0., 1.);
    if progress > 0. {
        let clip = Rect::from_min_size(rail.min, vec2(progress, rail.height()));
        ui.painter().with_clip_rect(clip).rect_filled(
            rect,
            radius,
            blend(toast_fill(), tint, 0.78),
        );
    }
}
impl Card<'_> {
    fn marker_width(&self) -> f32 {
        if self.artwork.is_some() {
            COVER
        } else {
            GLYPH
        }
    }
    fn measure(&self, ctx: &Context, width: f32) -> Measured {
        let chrome = 2. * PAD_X + self.marker_width() + CONTROL + 2. * GAP;
        let width = width.min(WIDTH);
        let foreground = toast_ink(ink());
        let secondary = toast_ink(ink_dim());
        let lay = |text: &str, size: f32, heavy: bool, color: Color32, wrap: f32, rows| {
            let mut job =
                egui::text::LayoutJob::simple(text.to_owned(), font(size, heavy), color, wrap);
            job.wrap.max_rows = rows;
            ctx.fonts(|fonts| fonts.layout_job(job))
        };
        let natural = lay(self.title, 14.5, true, foreground, f32::INFINITY, 1)
            .size()
            .x
            .max(
                lay(self.text, 13., false, secondary, f32::INFINITY, 1)
                    .size()
                    .x,
            );
        let action = self.action.map_or(0., |text| {
            (lay(text, 13.5, true, foreground, f32::INFINITY, 1).size().x + 14.).ceil()
        });
        let inline = self.action.is_some()
            && width - chrome - action - GAP >= if self.text.is_empty() { 70. } else { 132. };
        let copy = (width - chrome - if inline { action + GAP } else { 0. }).max(16.);
        let width = (natural.min(copy) + chrome + if inline { action + GAP } else { 0. })
            .max(MIN_WIDTH.min(width))
            .max(if !inline && action > 0. {
                chrome + action
            } else {
                0.
            })
            .min(width);
        let copy = (width - chrome - if inline { action + GAP } else { 0. }).max(16.);
        let title = lay(self.title, 14.5, true, foreground, copy, 2);
        let text = (!self.text.is_empty()).then(|| {
            lay(
                self.text,
                13.,
                false,
                secondary,
                copy,
                if self.artwork.is_some() {
                    1
                } else if self.tone == Tone::Bad {
                    3
                } else {
                    2
                },
            )
        });
        let row = (title.size().y + text.as_ref().map_or(0., |t| t.size().y + 2.))
            .max(CONTROL)
            .max(self.marker_width());
        let footer = if !inline && action > 0. {
            CONTROL + 2.
        } else {
            0.
        };
        Measured {
            size: vec2(width.ceil(), (row + 2. * PAD_Y + footer).ceil()),
            title,
            text,
            copy,
            action,
            inline,
            row,
        }
    }

    /// The area and hit testing use the same measured rectangle as the paint.
    /// No default-sized transparent Area or move animation covers the page.
    fn show(
        &self,
        ctx: &Context,
        bottom: Pos2,
        page: Rect,
        motion: bool,
        answer: &mut Answer,
    ) -> f32 {
        let measured = self.measure(ctx, page.width());
        let size = measured.size;
        if bottom.y - size.y < page.top() {
            return 0.;
        }
        let position = bottom - vec2(size.x / 2., size.y);
        let area = Area::new(self.id)
            .order(Order::Foreground)
            .fixed_pos(position)
            .default_size(size)
            .constrain_to(page)
            .sense(Sense::hover())
            .fade_in(false)
            .show(ctx, |ui| {
                let (r, _) = ui.allocate_exact_size(size, Sense::hover());
                paint_frame(ui, r);
                let tint = toast_ink(match self.tone {
                    Tone::Info => blend(ink_dim(), accent(), 0.42),
                    Tone::Good => blend(ink_dim(), success(), 0.72),
                    Tone::Bad => danger(),
                });
                let marker = self.marker_width();
                let text_x = r.left() + PAD_X + marker + GAP;
                let top = r.top() + PAD_Y;
                let mark = pos2(r.left() + PAD_X + marker / 2., top + measured.row / 2.);
                if let Some(preview) = self.artwork {
                    preview.paint(
                        ui,
                        Rect::from_center_size(mark, Vec2::splat(marker)),
                        self.glyph,
                        tint,
                    );
                } else {
                    ui.painter().text(
                        mark,
                        Align2::CENTER_CENTER,
                        self.glyph,
                        font(16., false),
                        tint,
                    );
                }
                let copy_height = measured.title.size().y
                    + measured.text.as_ref().map_or(0., |t| t.size().y + 2.);
                let copy_top = top + (measured.row - copy_height) / 2.;
                let copy =
                    Rect::from_min_size(pos2(text_x, copy_top), vec2(measured.copy, copy_height));
                let description = if self.text.is_empty() {
                    self.title.to_owned()
                } else {
                    format!("{} · {}", self.title, self.text)
                };
                let response = ui.interact(copy, self.id.with("copy"), Sense::hover());
                response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, &description));
                if measured.title.elided || measured.text.as_ref().is_some_and(|t| t.elided) {
                    response.on_hover_text(description);
                }
                let below = copy.min + vec2(0., measured.title.size().y + 2.);
                ui.painter()
                    .galley(copy.min, measured.title, toast_ink(ink()));
                if let Some(text) = measured.text {
                    ui.painter().galley(below, text, toast_ink(ink_dim()));
                }

                let close = Rect::from_min_size(
                    pos2(
                        r.right() - PAD_X - CONTROL,
                        top + (measured.row - CONTROL) / 2.,
                    ),
                    Vec2::splat(CONTROL),
                );
                answer.close = compact_button(
                    ui,
                    close,
                    self.id.with("close"),
                    X,
                    "Скрыть",
                    toast_ink(ink_dim()),
                    false,
                )
                .on_hover_text("Скрыть")
                .clicked();
                if let Some(name) = self.action {
                    let action_width = measured.action.min(r.width() - 2. * PAD_X);
                    let pos = if measured.inline {
                        pos2(
                            close.left() - GAP - action_width,
                            top + (measured.row - CONTROL) / 2.,
                        )
                    } else {
                        pos2(
                            r.right() - PAD_X - CONTROL - GAP - action_width,
                            top + measured.row + 2.,
                        )
                    };
                    let pos = pos2(pos.x.max(r.left() + PAD_X), pos.y);
                    let action = Rect::from_min_size(pos, vec2(action_width, CONTROL));
                    answer.act = compact_button(
                        ui,
                        action,
                        self.id.with("action"),
                        name,
                        name,
                        toast_ink(accent()),
                        true,
                    )
                    .clicked();
                }
                if let Some(left) = self.left {
                    paint_expiry(ui, r, left, tint);
                    if motion {
                        ctx.request_repaint_after(Duration::from_millis(33));
                    }
                }
            });
        answer.hovered = area.response.contains_pointer();
        size.y + GAP
    }
}

#[derive(Clone, Copy)]
enum Entry {
    Error,
    Undo(usize),
    Notice(usize),
}

fn toast_region(ctx: &Context, mini: bool) -> Rect {
    let screen = ctx.screen_rect();
    if mini {
        return screen.shrink(6.);
    }
    // CentralPanel does not consume available_rect. Keep the vertical bounds
    // left by the header/player, and the right edge left by the queue.
    let mut page = ctx.available_rect().intersect(screen).shrink(12.);
    if page.width() < 260. {
        // With an unusually wide custom sidebar and the queue open, widen the
        // narrow column towards the sidebar instead of covering the player.
        page.min.x = (page.right() - 260.).max(screen.left() + 12.);
    }
    page
}
/// Align the toast with the whole window, not the midpoint of the asymmetric
/// content column. Only constrain it when a sidebar/queue would cover it.
fn toast_anchor(ctx: &Context, page: Rect) -> Pos2 {
    let center = page.center().x;
    let slack = (page.width() - WIDTH).max(0.) / 2.;
    let x = ctx
        .screen_rect()
        .center()
        .x
        .clamp(center - slack, center + slack);
    pos2(x, page.bottom())
}
fn pager(ctx: &Context, bottom: Pos2, page: Rect, current: usize, total: usize) -> bool {
    let label = format!("{} / {}  {}", current + 1, total, CARET_RIGHT);
    let id = Id::new("notice-pages");
    let size = vec2(90., CONTROL);
    if bottom.y - size.y < page.top() || size.x > page.width() {
        return false;
    }
    Area::new(id)
        .order(Order::Foreground)
        .fixed_pos(bottom - vec2(size.x / 2., size.y))
        .default_size(size)
        .constrain_to(page)
        .sense(Sense::hover())
        .fade_in(false)
        .show(ctx, |ui| {
            let (r, _) = ui.allocate_exact_size(size, Sense::hover());
            paint_frame(ui, r);
            compact_button(
                ui,
                r,
                id.with("next"),
                &label,
                "Другие уведомления",
                toast_ink(ink_dim()),
                false,
            )
            .on_hover_text("Другие уведомления")
            .clicked()
        })
        .inner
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
        notices.list.push(Notice {
            key: notices.next,
            tone,
            title,
            text,
            action,
            until: Instant::now() + life,
        });
        self.ctx.request_repaint();
    }

    pub(super) fn drop_notice(&mut self, title: &str) {
        self.view
            .notices
            .list
            .retain(|notice| notice.title != title);
    }

    pub(super) fn toasts(&mut self, ctx: &Context) {
        let now = Instant::now();
        self.send_due_actions(now);
        let motion = self.prefs.motion;
        let mini = self.view.full_size.is_some();
        let page = toast_region(ctx, mini);
        let mut at = toast_anchor(ctx, page);
        let show_error = self.prepare_error(now) && !mini;
        let mut entries = Vec::new();
        if show_error {
            entries.push(Entry::Error);
        }
        entries.extend((0..self.view.pending_actions.len()).rev().map(Entry::Undo));
        if !mini {
            entries.extend((0..self.view.notices.list.len()).rev().map(Entry::Notice));
        }

        // All deadlines continue to run even for notices on another page.
        for pending in &self.view.pending_actions {
            ctx.request_repaint_after(pending.deadline.saturating_duration_since(now));
        }
        for notice in &self.view.notices.list {
            ctx.request_repaint_after(notice.until.saturating_duration_since(now));
        }

        let limit = if mini || page.height() < 280. {
            1
        } else if page.height() < 415. {
            2
        } else {
            3
        };
        let pages = entries.len().div_ceil(limit);
        let id = Id::new("notice-page-index");
        let newest_undo = self.view.pending_actions.last().map(|p| p.key);
        let (old_count, selected, old_undo) = ctx
            .data(|d| d.get_temp::<(usize, usize, Option<u64>)>(id))
            .unwrap_or_default();
        let selected = if old_count == entries.len() && old_undo == newest_undo && selected < pages
        {
            selected
        } else {
            0
        };
        ctx.data_mut(|d| d.insert_temp(id, (entries.len(), selected, newest_undo)));
        let mut decision = None;
        let mut hide = None;
        let mut run = None;
        if page.width() >= 144. {
            for entry in entries.iter().copied().skip(selected * limit).take(limit) {
                let mut answer = Answer::default();
                let card = match entry {
                    Entry::Undo(i) => {
                        let artwork = self.view.pending_actions[i].artwork.clone();
                        let image = artwork
                            .cover()
                            .filter(|url| !url.is_empty())
                            .and_then(|url| self.art(url))
                            .filter(|&id| id != self.logo.id());
                        let (preview, glyph) = ArtworkPreview::for_undo(&artwork, image);
                        let action = &self.view.pending_actions[i];
                        Card {
                            id: Id::new(("undo", action.key)),
                            tone: Tone::Info,
                            glyph,
                            artwork: Some(preview),
                            title: &action.label,
                            text: action.artwork.name(),
                            action: Some("Отменить"),
                            left: Some(
                                action.deadline.saturating_duration_since(now).as_secs_f32()
                                    / undo::DELAY.as_secs_f32(),
                            ),
                        }
                    }
                    Entry::Error => {
                        let (title, text) = split(&self.error);
                        Card {
                            id: Id::new(("error", &self.error)),
                            tone: Tone::Bad,
                            glyph: INFO,
                            artwork: None,
                            title,
                            text,
                            action: None,
                            left: self.view.notices.error.1.map(|until| {
                                until.saturating_duration_since(now).as_secs_f32() / 8.
                            }),
                        }
                    }
                    Entry::Notice(i) => {
                        let notice = &self.view.notices.list[i];
                        Card {
                            id: Id::new(("notice", notice.key)),
                            tone: notice.tone,
                            glyph: match notice.tone {
                                Tone::Info => INFO,
                                Tone::Good => CHECK,
                                Tone::Bad => INFO,
                            },
                            artwork: None,
                            title: &notice.title,
                            text: &notice.text,
                            action: notice.action.as_ref().map(|(name, _)| *name),
                            left: Some(
                                notice.until.saturating_duration_since(now).as_secs_f32()
                                    / if notice.action.is_some() { 12. } else { 5. },
                            ),
                        }
                    }
                };
                at.y -= card.show(ctx, at, page, motion, &mut answer);
                match entry {
                    Entry::Undo(i) => {
                        if answer.act || answer.close {
                            decision = Some((i, answer.close));
                        }
                        if motion {
                            ctx.request_repaint_after(Duration::from_millis(33));
                        }
                    }
                    Entry::Error => {
                        if answer.hovered {
                            let until = self
                                .view
                                .notices
                                .error
                                .1
                                .unwrap_or(now)
                                .max(now + Duration::from_secs(3));
                            self.view.notices.error.1 = Some(until);
                            ctx.request_repaint_after(until - now);
                        }
                        if answer.close {
                            self.clear_error_toast();
                        }
                    }
                    Entry::Notice(i) => {
                        let notice = &mut self.view.notices.list[i];
                        if answer.hovered {
                            notice.until = notice.until.max(now + Duration::from_secs(3));
                            ctx.request_repaint_after(notice.until - now);
                        }
                        if answer.act {
                            run = Some(notice.key);
                        }
                        if answer.close {
                            hide = Some(notice.key);
                        }
                    }
                }
            }
        }
        if pages > 1 && pager(ctx, at, page, selected, pages) {
            ctx.data_mut(|d| {
                d.insert_temp(id, (entries.len(), (selected + 1) % pages, newest_undo))
            });
            ctx.request_repaint();
        }
        if let Some((i, send)) = decision {
            self.finish_action(i, send);
        }
        let list = &mut self.view.notices.list;
        if let Some(i) = run.and_then(|key| list.iter().position(|n| n.key == key)) {
            if let Some((_, run)) = list.remove(i).action {
                run(self);
            }
            ctx.request_repaint();
        }
        self.view
            .notices
            .list
            .retain(|n| Some(n.key) != hide && n.until > now);
    }

    fn clear_error_toast(&mut self) {
        self.view.notices.error.1 = None;
        if !self.page_failed() {
            self.error.clear();
        }
        self.ctx.request_repaint();
    }

    fn prepare_error(&mut self, now: Instant) -> bool {
        // These screens show the error next to the thing that failed.
        let inline = self.login
            || self.view.create
            || self.page == Page::Lyrics
            || self.catalog_dialog_open();
        if self.error.is_empty() || inline || self.page_failed() {
            self.view.notices.error = Default::default();
            return false;
        }
        if self.view.notices.error.0 != self.error {
            self.view.notices.error = (self.error.clone(), Some(now + Duration::from_secs(8)));
        }
        let Some(until) = self.view.notices.error.1 else {
            return false;
        };
        if until <= now {
            self.clear_error_toast();
            return false;
        }
        self.ctx.request_repaint_after(until - now);
        true
    }
    /// The page has nothing to show because its request failed.
    pub(super) fn page_failed(&self) -> bool {
        let c = &self.content;
        !self.error.is_empty()
            && !self.loading
            && c.tracks.is_empty()
            && c.albums.is_empty()
            && matches!(
                self.page,
                Page::Playlist(..)
                    | Page::Album(_)
                    | Page::Liked
                    | Page::Disliked
                    | Page::Artist(_)
                    | Page::ArtistTracks(_)
                    | Page::ArtistAlbums(_)
                    | Page::Search
                    | Page::Wave
            )
    }

    pub(super) fn failed_page(&mut self, ui: &mut Ui) {
        ui.add_space(70.);
        ui.vertical_centered(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(56.), Sense::hover());
            ui.painter().circle_filled(r.center(), 28., raised());
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                MUSIC_NOTES_SIMPLE,
                font(24., false),
                ink_dim(),
            );
            ui.add_space(12.);
            label(ui, "Не получилось загрузить", 17., true, ink());
            ui.add_space(4.);
            ui.scope(|ui| {
                ui.set_max_width(380.);
                ui.add(
                    Label::new(
                        RichText::new(&self.error)
                            .font(font(12.5, false))
                            .color(ink_dim()),
                    )
                    .wrap(),
                );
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
    assert_eq!(
        split("Не удалось сохранить · нет сети"),
        ("Не удалось сохранить", "нет сети")
    );
    assert_eq!(split("Ошибка: 500"), ("Ошибка: 500", ""));
    assert_eq!(split("Трек недоступен"), ("Трек недоступен", ""));
}

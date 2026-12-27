use super::*;

struct Skeleton {
    phase: Option<f32>,
}

impl Skeleton {
    fn new(ui: &Ui, motion: bool) -> Self {
        let phase = motion.then(|| {
            ui.ctx().request_repaint_after(Duration::from_millis(28));
            ui.input(|input| (input.time / 1.35).rem_euclid(1.) as f32)
        });
        Self { phase }
    }

    fn block(&self, ui: &Ui, rect: Rect, radius: f32, anchor: Rect) {
        if !ui.is_rect_visible(rect) {
            return;
        }
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        painter.rect_filled(rect, radius, surface());
        if let Some(phase) = self.phase {
            let span = anchor.width().max(100.) * 0.3;
            let center = anchor.left() - span + phase * (anchor.width() + span * 2.);
            let mut mesh = egui::Mesh::default();
            let uv = egui::epaint::WHITE_UV;
            let left = center - span;
            let right = center + span;
            for (x, alpha) in [(left, 0), (center, 18), (right, 0)] {
                let color = Color32::from_white_alpha(alpha);
                for y in [rect.top() + 2., rect.bottom() - 2.] {
                    mesh.vertices.push(egui::epaint::Vertex {
                        pos: pos2(x, y),
                        uv,
                        color,
                    });
                }
            }
            mesh.indices.extend([0, 1, 2, 1, 3, 2, 2, 3, 4, 3, 5, 4]);
            painter.add(egui::Shape::mesh(mesh));
        }
    }

    fn tracks(&self, ui: &mut Ui, width: f32) {
        let count = ((ui.clip_rect().bottom() - ui.next_widget_position().y) / 51.)
            .ceil()
            .clamp(2., 12.) as usize;
        for i in 0..count {
            let (row, _) = ui.allocate_exact_size(vec2(width, 46.), Sense::hover());
            let x = row.left() + 12.;
            let y = row.center().y;
            self.block(
                ui,
                Rect::from_min_size(pos2(x, y - 17.), Vec2::splat(34.)),
                7.,
                row,
            );
            let title = [0.26, 0.35, 0.2, 0.31][i % 4];
            self.block(
                ui,
                Rect::from_min_size(pos2(x + 46., y - 12.), vec2(width * title, 9.)),
                4.,
                row,
            );
            self.block(
                ui,
                Rect::from_min_size(pos2(x + 46., y + 5.), vec2(width * 0.16, 7.)),
                4.,
                row,
            );
            if width > 400. {
                self.block(
                    ui,
                    Rect::from_min_size(
                        pos2(row.left() + width * 0.61, y - 4.),
                        vec2(width * 0.18, 8.),
                    ),
                    4.,
                    row,
                );
            }
            self.block(
                ui,
                Rect::from_min_size(pos2(row.right() - 42., y - 4.), vec2(30., 8.)),
                4.,
                row,
            );
        }
    }
}

impl App {
    pub(super) fn tracks_skeleton(&self, ui: &mut Ui) {
        Skeleton::new(ui, self.prefs.motion).tracks(ui, ui.available_width());
    }

    pub(super) fn page_skeleton(&self, ui: &mut Ui) {
        let skeleton = Skeleton::new(ui, self.prefs.motion);
        let width = ui.available_width();
        match self.page {
            Page::Playlist(..) | Page::Artist(_) | Page::Album(_) | Page::Liked => {
                let side = (width * 0.34).clamp(65., 178.);
                let (hero, _) = ui.allocate_exact_size(vec2(width, side), Sense::hover());
                skeleton.block(
                    ui,
                    Rect::from_min_size(hero.min, Vec2::splat(side)),
                    10.,
                    hero,
                );
                let x = hero.left() + side + 16.;
                let rest = (hero.right() - x).max(1.);
                let y = hero.center().y;
                for (offset, fraction, height) in [
                    (-37., 0.24, 9.),
                    (-18., 0.68, 23.),
                    (14., 0.44, 9.),
                    (34., 0.38, 29.),
                ] {
                    skeleton.block(
                        ui,
                        Rect::from_min_size(pos2(x, y + offset), vec2(rest * fraction, height)),
                        5.,
                        hero,
                    );
                }
            }
            Page::Home | Page::Wave => {
                let (hero, _) = ui.allocate_exact_size(vec2(width, 152.), Sense::hover());
                skeleton.block(ui, hero, 12., hero);
            }
            _ => {
                let (heading, _) =
                    ui.allocate_exact_size(vec2((width * 0.46).min(310.), 30.), Sense::hover());
                skeleton.block(ui, heading, 6., heading);
            }
        }
        ui.add_space(18.);
        if matches!(
            self.page,
            Page::Collection | Page::ArtistAlbums(_) | Page::Home
        ) {
            let columns = ((width + 12.) / 144.).floor().max(1.) as usize;
            let side = ((width - 12. * (columns - 1) as f32) / columns as f32).min(180.);
            for _ in 0..2 {
                let (row, _) = ui.allocate_exact_size(vec2(width, side + 23.), Sense::hover());
                for column in 0..columns {
                    let x = row.left() + column as f32 * (side + 12.);
                    skeleton.block(
                        ui,
                        Rect::from_min_size(pos2(x, row.top()), Vec2::splat(side)),
                        8.,
                        row,
                    );
                    skeleton.block(
                        ui,
                        Rect::from_min_size(pos2(x, row.top() + side + 7.), vec2(side * 0.63, 8.)),
                        4.,
                        row,
                    );
                }
            }
        } else {
            skeleton.tracks(ui, width);
        }
    }
}

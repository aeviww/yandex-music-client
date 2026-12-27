use super::*;

pub(crate) struct ArtworkViewer {
    title: String,
    photos: Vec<String>,
    index: usize,
    pending: bool,
    asset: Option<(TextureHandle, Vec<u8>, image::ImageFormat)>,
    error: Option<String>,
}

impl App {
    pub(super) fn open_artwork(&mut self, title: &str, photos: impl IntoIterator<Item = String>) {
        let mut seen = HashSet::new();
        let photos: Vec<_> = photos
            .into_iter()
            .filter(|url| !url.is_empty() && seen.insert(url.clone()))
            .collect();
        if !photos.is_empty() {
            self.view.artwork_viewer = Some(ArtworkViewer {
                title: title.into(),
                photos,
                index: 0,
                pending: false,
                asset: None,
                error: None,
            });
            self.ctx.request_repaint();
        }
    }

    pub(super) fn artwork_viewer(&mut self, ctx: &Context) {
        let Some(mut viewer) = self.view.artwork_viewer.take() else {
            return;
        };
        if !viewer.pending && viewer.asset.is_none() && viewer.error.is_none() {
            viewer.pending = true;
            let source = viewer.photos[viewer.index].clone();
            let requested = source.clone();
            let api = self.api.clone();
            self.task(
                async move { crate::image_cache::load(&api, &source, 1800).await },
                move |app, result| {
                    if let Some(viewer) = &mut app.view.artwork_viewer {
                        if viewer.photos.get(viewer.index) != Some(&requested) {
                            return;
                        }
                        viewer.pending = false;
                        match result {
                            Ok(art) => {
                                let texture = app.ctx.load_texture(
                                    "artwork-viewer",
                                    art.image,
                                    TextureOptions::LINEAR,
                                );
                                viewer.asset = Some((texture, art.original, art.format));
                            }
                            Err(error) => viewer.error = Some(error),
                        }
                    }
                },
            );
        }
        let count = viewer.photos.len();
        let mut step = ctx.input(|input| {
            i32::from(input.key_pressed(Key::ArrowRight))
                - i32::from(input.key_pressed(Key::ArrowLeft))
        });
        let mut closed = false;
        let size = ctx.screen_rect().size() - vec2(48., 110.);
        let width = size.x.max(170.);
        let height = size.y.max(48.);
        let modal = Modal::new(Id::new("artwork-viewer"))
            .frame(
                egui::Frame::new()
                    .fill(surface())
                    .corner_radius(12.)
                    .inner_margin(12),
            )
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.horizontal(|ui| {
                    label(ui, &viewer.title, 15., true, ink());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        closed = icon(ui, X, "Закрыть", ink_dim());
                        if let Some((_, bytes, format)) = &viewer.asset {
                            if icon(ui, DOWNLOAD_SIMPLE, "Скачать изображение", ink_dim())
                            {
                                if let Err(error) = export_artwork(&viewer.title, *format, bytes) {
                                    viewer.error = Some(error);
                                }
                            }
                        }
                        if count > 1 {
                            label(
                                ui,
                                format!("{} / {count}", viewer.index + 1),
                                12.,
                                false,
                                ink_dim(),
                            );
                        }
                    });
                });
                ui.allocate_ui_with_layout(
                    vec2(width, height),
                    Layout::centered_and_justified(Direction::TopDown),
                    |ui| {
                        if let Some((texture, _, _)) = &viewer.asset {
                            let original = texture.size_vec2();
                            let scale = (width / original.x).min(height / original.y);
                            ui.add(Image::new((texture.id(), original * scale)));
                        } else if viewer.pending {
                            ui.spinner();
                        } else if ui.button("Повторить загрузку").clicked() {
                            viewer.error = None;
                        }
                    },
                );
                if count > 1 {
                    ui.horizontal(|ui| {
                        if icon(ui, CARET_LEFT, "Предыдущее фото", ink_dim()) {
                            step = -1;
                        }
                        if icon(ui, CARET_RIGHT, "Следующее фото", ink_dim()) {
                            step = 1;
                        }
                    });
                }
                if let Some(error) = &viewer.error {
                    ui.colored_label(Color32::LIGHT_RED, error);
                }
            });
        if step != 0 && count > 1 {
            viewer.index = (viewer.index as i32 + step).rem_euclid(count as i32) as usize;
            viewer.pending = false;
            viewer.asset = None;
            viewer.error = None;
            ctx.request_repaint();
        }
        if !closed && !modal.should_close() {
            self.view.artwork_viewer = Some(viewer);
        }
    }
}

fn export_artwork(title: &str, format: image::ImageFormat, bytes: &[u8]) -> Result<(), String> {
    let name: String = title
        .chars()
        .filter(|c| !c.is_control() && !"/\\:*?\"<>|".contains(*c))
        .take(80)
        .collect();
    let name = name.trim().trim_end_matches('.');
    let name = if name.is_empty() {
        "Обложка"
    } else {
        name
    };
    let ext = format.extensions_str().first().copied().unwrap_or("img");
    if let Some(path) = rfd::FileDialog::new()
        .set_file_name(format!("{name}.{ext}"))
        .add_filter("Изображение", &[ext])
        .save_file()
    {
        std::fs::write(path, bytes).map_err(|error| error.to_string())?;
    }
    Ok(())
}

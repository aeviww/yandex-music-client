use super::*;
use crate::ui::site_dialog::{self, Choice};

pub(super) enum Install {
    Loading(Arc<()>),
    Ready(Entry),
    Error(String),
}

#[derive(serde::Deserialize)]
struct Bundle {
    design: Option<studio::Design>,
    #[serde(default)]
    images: studio::files::Images,
}

async fn download_bundle(mut entry: Entry) -> Result<Entry, String> {
    let bad = || "Не удалось загрузить оформление темы".to_string();
    let mut response = crate::network::builder()
        .timeout(Duration::from_secs(40)).build().map_err(|_| bad())?
        .get(format!("{}/api/v1/themes/{}/bundle", site_origin(), entry.id))
        .send().await.and_then(|r| r.error_for_status()).map_err(|_| bad())?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| bad())? {
        if bytes.len() + chunk.len() > 12 * 1024 * 1024 { return Err(bad()); }
        bytes.extend_from_slice(&chunk);
    }
    tokio::task::spawn_blocking(move || {
        let bundle: Bundle = serde_json::from_slice(&bytes).map_err(|_| bad())?;
        if let Some(design) = bundle.design {
            design.validate()?;
            entry.design = Some(design);
        }
        let mut style = bundle.images.unpack()?;
        style.design = LocalStyle::standard().design;
        entry.assets = Some(style);
        Ok(entry)
    }).await.map_err(|e| e.to_string())?
}

impl App {
    fn finish_theme_install(&mut self, entry: Entry) {
        entry.apply(&mut self.prefs);
        if let Err(error) = self.try_save_prefs() {
            self.theme_catalog.install = Some(Install::Error(format!("Тема включена, но не сохранена: {error}")));
        }
        self.ctx.request_repaint();
    }

    pub(crate) fn request_theme(&mut self, id: String) {
        if self.theme_catalog.install.is_some() {
            return;
        }
        // Built-in screenshots and layouts ship together, even with an older website.
        if let Some(entry) = collection().into_iter().find(|entry| entry.id == id) {
            self.theme_catalog.install = Some(Install::Ready(entry));
            return;
        }
        let pending = Arc::new(());
        self.theme_catalog.install = Some(Install::Loading(pending.clone()));
        self.task(fetch(), move |app, result| {
            // An earlier request may finish after the dialog was dismissed or reopened.
            if !matches!(&app.theme_catalog.install,Some(Install::Loading(active)) if Arc::ptr_eq(active,&pending)){return;}
            let state = match result {
                Ok(items) => match items.into_iter().find(|e| e.id == id) {
                    Some(entry) => Install::Ready(entry),
                    None => Install::Error("Такой темы в каталоге больше нет.".into()),
                },
                Err(error) => Install::Error(error),
            };
            app.theme_catalog.install = Some(state);
        });
    }

    pub(crate) fn theme_install_ui(&mut self, ctx: &Context) {
        let sample = matches!(self.theme_catalog.install, Some(Install::Ready(_)))
            .then(|| self.theme_playback_sample());
        let Some(state) = &self.theme_catalog.install else {
            return;
        };
        let action = match state {
            Install::Ready(entry) if entry.installed(&self.prefs).is_some() => {
                Some("Включить тему")
            }
            Install::Ready(_) => Some("Установить тему"),
            _ => None,
        };
        let choice = site_dialog::show(self, ctx, "theme-install", action, |ui| match state {
            Install::Loading(_) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    label(ui, "Загружаем тему…", 16., true, ink());
                });
            }
            Install::Error(message) => {
                label(ui, "Не удалось установить тему", 20., true, ink());
                ui.add_space(10.);
                site_dialog::paragraph(ui, message, 15.);
            }
            Install::Ready(entry) => {
                ui.add(
                    Label::new(
                        RichText::new(&entry.name)
                            .font(font(22., true))
                            .color(ink()),
                    )
                    .wrap(),
                );
                ui.add_space(7.);
                site_dialog::paragraph(ui, &entry.description, 14.);
                ui.add_space(4.);
                let author = entry.author();
                label(ui, format!("Автор: {author}"), 13., false, ink_muted());
                ui.add_space(18.);
                let mode = entry.volume_display.unwrap_or(studio::VolumeDisplay::Both);
                let tint = entry.accent.map_or(self.accent(), rgb);
                if let Some(texture) = preview_texture(ui.ctx(), &entry.id) {
                    let width = ui.available_width();
                    ui.add(Image::new((texture, vec2(width, width * 2. / 3.))).corner_radius(10));
                } else if let Some(sample) = &sample {
                    preview(ui, entry.palette, mode, tint, sample);
                }
            }
        });
        if choice == Choice::Dismiss {
            self.theme_catalog.install = None;
        } else if choice == Choice::Accept {
            if let Some(Install::Ready(entry)) = self.theme_catalog.install.take() {
                if entry.bundle_hash.is_some() && entry.installed(&self.prefs).is_none() {
                    let token = Arc::new(());
                    self.theme_catalog.install = Some(Install::Loading(token.clone()));
                    self.task(download_bundle(entry), move |app, result| {
                        if !matches!(&app.theme_catalog.install, Some(Install::Loading(id)) if Arc::ptr_eq(id,&token)) { return; }
                        app.theme_catalog.install = None;
                        match result {
                            Ok(entry) => app.finish_theme_install(entry),
                            Err(e) => app.theme_catalog.install = Some(Install::Error(e)),
                        }
                    });
                } else {
                    self.finish_theme_install(entry);
                }
            }
        }
    }
}

fn preview(
    ui: &mut Ui,
    p: ThemePalette,
    mode: studio::VolumeDisplay,
    accent: Color32,
    sample: &studio::PlaybackSample,
) {
    use studio::VolumeDisplay;
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 165.), Sense::hover());
    let paint = ui.painter();
    let bg = rgb(p.background);
    let fg = rgb(p.text);
    let dim = blend(bg, fg, 0.70);
    paint.rect_filled(r, 16., bg);
    paint.rect_stroke(
        r,
        16.,
        Stroke::new(1_f32, blend(bg, fg, 0.17)),
        StrokeKind::Inside,
    );
    let bar = r.shrink(12.);
    let art = Rect::from_min_size(bar.min, Vec2::splat(76.));
    if let Some(texture) = sample.cover {
        Image::new((texture, art.size()))
            .corner_radius(10)
            .paint_at(ui, art);
    } else {
        paint.rect_filled(art, 10., rgb(p.raised));
        let c = art.center();
        paint.circle_filled(c + vec2(9., -10.), 13., fg);
        for layer in 0..3 {
            let color = [blend(rgb(p.hover), fg, 0.3), rgb(p.hover), rgb(p.surface)][layer];
            let mut mesh = Mesh::default();
            for i in 0..=76 {
                let x = i as f32;
                let y = 36.
                    + 8. * layer as f32
                    + 8. * (x / 14. + layer as f32 * 2.).sin()
                    + 2. * (x / 6.).cos();
                let edge = (10. - x.min(76. - x)).max(0.);
                mesh.colored_vertex(art.min + vec2(x, y), color);
                mesh.colored_vertex(art.min + vec2(x, 66. + (100. - edge * edge).sqrt()), color);
                if i > 0 {
                    let k = i * 2;
                    mesh.add_triangle(k - 2, k - 1, k);
                    mesh.add_triangle(k - 1, k, k + 1);
                }
            }
            paint.add(mesh);
        }
    }
    let text = art.right_center() + vec2(14., 0.);
    let play = bar.right_top() + vec2(-24., 38.);
    let text_width = (play.x - 30. - text.x).max(1.);
    for (line, dy, size, bold, color) in [
        (sample.title.as_str(), -11., 16., true, fg),
        (sample.artists.as_str(), 12., 14., false, dim),
    ] {
        let mut job =
            egui::text::LayoutJob::simple_singleline(line.to_owned(), font(size, bold), color);
        job.wrap.max_width = text_width;
        job.wrap.max_rows = 1;
        let galley = paint.layout_job(job);
        let y = text.y + dy - galley.size().y / 2.;
        paint.galley(pos2(text.x, y), galley, color);
    }
    paint.circle_filled(play, 22., accent);
    paint.text(
        play + vec2(1., 0.),
        Align2::CENTER_CENTER,
        PLAY_FILL,
        font(21., false),
        accent_text(accent),
    );
    let rail = |left: Pos2, w: f32, value: f32| {
        let line = Rect::from_min_size(left - vec2(0., 2.), vec2(w, 4.));
        paint.rect_filled(line, 2., rgb(p.hover));
        paint.rect_filled(
            Rect::from_min_size(line.min, vec2(w * value, 4.)),
            2.,
            accent,
        );
        paint.circle_filled(left + vec2(w * value, 0.), 4., accent);
    };
    rail(
        bar.left_top() + vec2(5., 95.),
        bar.width() - 10.,
        sample.progress(),
    );
    let bottom = bar.left_bottom() + vec2(4., -15.);
    paint.text(
        bottom,
        Align2::LEFT_CENTER,
        format!(
            "{}   /   {}",
            clock(sample.position),
            clock(sample.duration)
        ),
        font(13., false),
        dim,
    );
    let percent = mode != VolumeDisplay::Slider;
    let w = if mode == VolumeDisplay::Percent {
        0.
    } else {
        (bar.width() * 0.22).min(84.)
    };
    let end = bar.right() - 4.;
    let start = end - w - if percent { 47. } else { 0. };
    paint.text(
        pos2(start - 18., bottom.y),
        Align2::CENTER_CENTER,
        SPEAKER_HIGH,
        font(17., false),
        fg,
    );
    if w > 0. {
        rail(pos2(start, bottom.y), w, 0.65);
    }
    if percent {
        paint.text(
            pos2(end, bottom.y),
            Align2::RIGHT_CENTER,
            "65%",
            font(14., true),
            fg,
        );
    }
}

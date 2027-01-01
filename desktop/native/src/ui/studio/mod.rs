use super::*;
mod actions;
mod arrange;
mod design;
pub(super) mod effects;
pub(super) mod files;
pub(super) mod library;
mod look;
pub(super) mod layout;
mod widgets;
pub(crate) use layout::VolumeDisplay;
pub(super) mod media;
mod paint;
mod preview;
mod rail;
mod sample;
pub(super) use look::theme_grid;
pub(super) use look::Tab;
pub(super) use sample::PlaybackSample;
use design::Corners;
pub(crate) use design::LocalStyle;
pub(crate) use library::OwnTheme;
pub(super) use design::{Design, Shape};
pub(super) use rail::Rail;

thread_local! {
    static RADII:std::cell::Cell<Corners>=std::cell::Cell::new(Corners::default());
}
pub(super) const SCALES: [f32; 5] = [0.9, 1., 1.1, 1.2, 1.3];
pub(super) fn corners() -> Corners {
    RADII.get()
}

#[derive(Default)]
struct Clips {
    logo: Option<media::Clip>,
    search: Option<media::Clip>,
    volume: Option<media::Clip>,
    background: Option<media::Clip>,
    button: Option<media::Clip>,
    marker: Option<media::Clip>,
}
#[derive(Default)]
pub(crate) struct Studio {
    pub(crate) tab: look::Tab,
    clips: Clips,
    /// Images the clips were loaded from.
    images: [String; 6],
    edits: look::Edits,
    /// Key of the own theme waiting for a delete confirmation.
    deleting: Option<String>,
    generation: u64,
    busy: bool,
    message: String,
}

impl Studio {
    pub(super) fn cancel_dialog(&mut self) -> bool {
        self.deleting.take().is_some()
    }
    pub(super) fn reset(&mut self) {
        *self = Self {
            generation: self.generation.wrapping_add(1),
            ..Self::default()
        };
    }

    pub(super) fn wallpaper(&mut self, ui: &Ui, p: &Prefs) {
        if let Some(clip) = &mut self.clips.background {
            clip.background(
                ui,
                ui.max_rect(),
                p.local_style.design.wallpaper_opacity,
                p.motion,
            );
        }
        p.design().effects.active(p.motion).paint(ui, ui.max_rect(), false);
    }
    pub(super) fn button(&mut self, ctx: &Context, p: &Prefs) -> Option<TextureId> {
        self.clips
            .button
            .as_mut()
            .map(|clip| clip.texture(ctx, p.motion))
    }
    pub(super) fn rail<'a>(
        &'a mut self,
        ctx: &Context,
        p: &'a Prefs,
        spectrum: &'a [f32; 32],
    ) -> Rail<'a> {
        Rail {
            effects: p.design().effects.active(p.motion),
            style: rail::RailStyle::from(p.design()),
            spectrum,
            marker: self
                .clips
                .marker
                .as_mut()
                .map(|clip| clip.texture(ctx, p.motion)),
        }
    }
}
impl LocalStyle {
    fn images(&self) -> [String; 6] {
        [
            &self.logo,
            &self.search,
            &self.volume,
            &self.wallpaper,
            &self.play,
            &self.knob,
        ]
        .map(String::clone)
    }
}
impl Prefs {
    pub(crate) fn design(&self) -> &Design {
        &self.local_style.design
    }
}
impl App {
    /// Applies the interface scale; Ctrl + and Ctrl − change the same setting.
    pub(super) fn sync_scale(&mut self, ctx: &Context) {
        let zoom = ctx.zoom_factor();
        if self.view.scale != self.prefs.scale {
            self.prefs.scale = self.prefs.scale.clamp(SCALES[0], SCALES[SCALES.len() - 1]);
            self.view.scale = self.prefs.scale;
            ctx.set_zoom_factor(self.prefs.scale);
        } else if zoom != self.prefs.scale {
            self.prefs.scale = zoom.clamp(SCALES[0], SCALES[SCALES.len() - 1]);
        }
    }
    pub(super) fn prepare_studio(&mut self, ctx: &Context) {
        let corners = self.prefs.design().corners;
        if RADII.replace(corners) != corners {
            refresh_style(ctx);
        }
        let style = self.prefs.local_style.clone();
        let images = style.images();
        if self.studio.images == images {
            return;
        }
        self.studio.images = images;
        self.studio.generation = self.studio.generation.wrapping_add(1);
        if self.studio.images.iter().all(String::is_empty) {
            self.studio.clips = Clips::default();
            self.studio.busy = false;
            return;
        }
        let generation = self.studio.generation;
        self.studio.busy = true;
        self.task(
            async move {
                tokio::task::spawn_blocking(move || {
                    let mut errors = Vec::new();
                    let mut load = |key: &str, bg| {
                        if key.is_empty() {
                            return None;
                        }
                        match media::bytes(key).and_then(|data| media::decode(&data, bg)) {
                            Ok(clip) => Some(clip),
                            Err(e) => {
                                errors.push(e);
                                None
                            }
                        }
                    };
                    (
                        Clips {
                            logo: load(&style.logo, false),
                            search: load(&style.search, false),
                            volume: load(&style.volume, false),
                            background: load(&style.wallpaper, true),
                            button: load(&style.play, false),
                            marker: load(&style.knob, false),
                        },
                        errors.join(", "),
                    )
                })
                .await
                .map_err(|e| e.to_string())
            },
            move |app, res| {
                if generation != app.studio.generation {
                    return;
                }
                app.studio.busy = false;
                match res {
                    Ok((clips, message)) => {
                        app.studio.clips = clips;
                        app.studio.message = message
                    }
                    Err(e) => app.studio.message = e,
                }
            },
        );
    }
}

pub(super) fn paint_glyph(ui: &Ui, rect: Rect, symbol: &str) {
    ui.painter().circle_filled(
        rect.center(),
        rect.width() * 0.29,
        Color32::from_black_alpha(125),
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        symbol,
        font(12., false),
        Color32::WHITE,
    );
}

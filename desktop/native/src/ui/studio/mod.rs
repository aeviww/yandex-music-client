use super::*;
mod actions;
mod arrange;
mod design;
mod editor;
mod files;
pub(super) mod layout;
mod tabs;
pub(crate) use layout::VolumeDisplay;
mod media;
mod paint;
mod panel_sample;
mod presets;
mod preview;
mod rail;
mod sample;
use design::Corners;
pub(crate) use design::LocalStyle;
pub(super) use design::{Design, Shape};
pub(super) use rail::Rail;

thread_local! {
    static RADII:std::cell::Cell<Corners>=std::cell::Cell::new(Corners::default());
}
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
    pub(crate) editing: bool,
    pub(crate) tab: usize,
    panel: Option<arrange::Target>,
    asset_focus: Option<actions::Slot>,
    sample_level: Option<f32>,
    clips: Clips,
    pending: Option<actions::Replacement>,
    edits: editor::Edits,
    preset: Option<Design>,
    last_theme: String,
    initialized: bool,
    generation: u64,
    busy: bool,
    message: String,
}

impl Studio {
    pub(super) fn cancel_dialog(&mut self) -> bool {
        self.pending.take().is_some() || (self.tab == 3 && self.panel.take().is_some())
    }
    pub(super) fn reset(&mut self) {
        *self = Self {
            generation: self.generation.wrapping_add(1),
            ..Self::default()
        };
    }

    pub(super) fn wallpaper(&mut self, ui: &Ui, p: &Prefs) {
        if p.theme != "custom" {
            return;
        }
        if let Some(clip) = &mut self.clips.background {
            clip.background(
                ui,
                ui.max_rect(),
                p.local_style.design.wallpaper_opacity,
                p.motion,
            );
        }
    }
    pub(super) fn button(&mut self, ctx: &Context, p: &Prefs) -> Option<TextureId> {
        if p.theme != "custom" {
            return None;
        }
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
    ) -> Option<Rail<'a>> {
        Some(Rail {
            style: rail::RailStyle::from(if p.theme == "custom" {
                &p.local_style.design
            } else {
                self.preset.as_ref()?
            }),
            spectrum,
            marker: (p.theme == "custom")
                .then(|| {
                    self.clips
                        .marker
                        .as_mut()
                        .map(|clip| clip.texture(ctx, p.motion))
                })
                .flatten(),
        })
    }
}
impl App {
    pub(super) fn prepare_studio(&mut self, ctx: &Context) {
        if self.studio.last_theme != self.prefs.theme {
            self.studio.last_theme = self.prefs.theme.clone();
            self.studio.preset = presets::preset(&self.prefs.theme);
        }
        let corners = self
            .studio
            .design(&self.prefs)
            .map(|d| d.corners)
            .unwrap_or_default();
        if RADII.replace(corners) != corners {
            ctx.data_mut(|d| d.remove::<ThemePalette>(Id::new("app-palette")));
        }
        if self.studio.initialized || self.prefs.theme != "custom" {
            return;
        }
        self.studio.initialized = true;
        let style = self.prefs.local_style.clone();
        if style.wallpaper.is_empty()
            && style.play.is_empty()
            && style.knob.is_empty()
            && style.logo.is_empty()
            && style.search.is_empty()
            && style.volume.is_empty()
        {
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

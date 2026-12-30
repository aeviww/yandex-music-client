use super::*;
use rfd::FileDialog;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Slot {
    Wallpaper,
    Play,
    Knob,
    Logo,
    Search,
    Volume,
}
pub(super) enum Action {
    Import,
    Export,
    Choose(Slot),
}

impl App {
    pub(super) fn studio_file(&mut self, action: Action) {
        let generation = self.studio.generation;
        let json = || FileDialog::new().add_filter("Тема mashiro", &["json"]);
        match action {
            Action::Export => {
                if let Some(path) = json().set_file_name("mashiro.theme.json").save_file() {
                    self.studio.message = files::export(&path, &self.prefs)
                        .map_or_else(|e| e, |_| "Тема сохранена".into());
                }
            }
            Action::Import => {
                let Some(path) = json().pick_file() else {
                    return;
                };
                self.studio.busy = true;
                self.task(
                    async move {
                        tokio::task::spawn_blocking(move || files::import(&path))
                            .await
                            .map_err(|e| e.to_string())?
                    },
                    move |app, res| {
                        if generation != app.studio.generation {
                            return;
                        }
                        app.studio.busy = false;
                        match res {
                            Err(e) => app.studio.message = e,
                            Ok(doc) => {
                                if app.studio.editing && app.page == Page::Settings {
                                    app.studio.pending = Some(Replacement::Import(Box::new(doc)));
                                }
                            }
                        }
                    },
                );
            }
            Action::Choose(slot) => {
                let Some(path) = FileDialog::new()
                    .add_filter("Изображение", &["png", "jpg", "jpeg", "webp", "gif"])
                    .pick_file()
                else {
                    return;
                };
                self.studio.busy = true;
                self.task(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            let bytes = media::read(&path, media::MAX_BYTES)?;
                            let clip = media::decode(&bytes, slot == Slot::Wallpaper)?;
                            Ok((media::store(&bytes)?, clip))
                        })
                        .await
                        .map_err(|e| e.to_string())?
                    },
                    move |app, res| {
                        if generation != app.studio.generation {
                            return;
                        }
                        app.studio.busy = false;
                        match res {
                            Err(e) => app.studio.message = e,
                            Ok((key, clip)) => {
                                let s = &mut app.prefs.local_style;
                                let c = &mut app.studio.clips;
                                match slot {
                                    Slot::Logo => {
                                        s.logo = key;
                                        c.logo = Some(clip);
                                    }
                                    Slot::Search => {
                                        s.search = key;
                                        c.search = Some(clip);
                                    }
                                    Slot::Volume => {
                                        s.volume = key;
                                        c.volume = Some(clip);
                                    }
                                    Slot::Wallpaper => {
                                        s.wallpaper = key;
                                        c.background = Some(clip);
                                    }
                                    Slot::Play => {
                                        s.play = key;
                                        c.button = Some(clip);
                                    }
                                    Slot::Knob => {
                                        s.knob = key;
                                        c.marker = Some(clip);
                                    }
                                }
                                app.studio.saved(app.try_save_prefs());
                            }
                        }
                    },
                );
            }
        }
    }
}
impl Studio {
    fn saved(&mut self, result: Result<(), String>) {
        self.message = result.map_or_else(
            |e| format!("Не удалось сохранить: {e}"),
            |_| "Готово".into(),
        );
    }
}

pub(super) enum Replacement {
    Create,
    Import(Box<files::Imported>),
}
impl Replacement {
    pub(super) fn apply(self, p: &mut Prefs, studio: &mut Studio) {
        match self {
            Self::Create => {
                p.custom_palette = theme::active_palette();
                let mut design = presets::preset(&p.theme).unwrap_or_default();
                let mode = p.volume_display(&design.layout.player.volume);
                design.layout.player.volume.set_mode(mode);
                p.local_style = LocalStyle {
                    design,
                    ..Default::default()
                };
                p.design_name = "Моя тема".into();
                p.design_description.clear();
                studio.clips = Clips::default();
            }
            Self::Import(doc) => {
                p.custom_palette = doc.palette;
                p.local_style = doc.style;
                p.design_name = doc.name;
                p.design_description = doc.description;
                if let Some(accent) = doc.accent {
                    p.accent = accent;
                }
                studio.clips = doc.clips;
            }
        }
        p.theme = "custom".into();
        studio.initialized = true;
        studio.tab = 0;
        studio.message.clear();
    }
}

#[test]
fn replacement_is_staged_until_confirmed_and_survives_reload() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.json");
    let mut p = Prefs::default();
    let mut studio = Studio::default();
    let mut new = Prefs::default();
    new.design_name = "Сумерки".into();
    new.custom_palette.surface = [12, 19, 44];
    new.local_style.design.shape = Shape::Arc;
    let player = &mut new.local_style.design.layout.player;
    player.volume.set_mode(VolumeDisplay::Percent);
    player.volume.shape = Shape::Wave;
    player.items.swap(5, 7);
    player.items[4].hidden = true;
    files::export(&path, &new).unwrap();
    let original = serde_json::to_value(&p).unwrap();
    studio.pending = Some(Replacement::Import(Box::new(files::import(&path).unwrap())));
    assert!(studio.cancel_dialog());
    assert_eq!(serde_json::to_value(&p).unwrap(), original);
    Replacement::Import(Box::new(files::import(&path).unwrap())).apply(&mut p, &mut studio);
    let restored: Prefs = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
    assert_eq!(restored.design_name, new.design_name);
    assert!(restored.local_style == new.local_style);
    assert!(restored.custom_palette == new.custom_palette);
    let saved = serde_json::to_value(&p).unwrap();
    std::fs::write(&path, b"{bad").unwrap();
    assert!(
        matches!(files::import(&path),Err(message) if message.contains("Ошибка JSON в строке 1"))
    );
    assert_eq!(serde_json::to_value(&p).unwrap(), saved);
}

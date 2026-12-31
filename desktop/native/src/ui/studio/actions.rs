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
impl Slot {
    /// Place in `LocalStyle::images`.
    pub fn index(self) -> usize {
        match self {
            Self::Logo => 0,
            Self::Search => 1,
            Self::Volume => 2,
            Self::Wallpaper => 3,
            Self::Play => 4,
            Self::Knob => 5,
        }
    }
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
                let name: String = self
                    .prefs
                    .theme_title()
                    .chars()
                    .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
                    .collect();
                let name = if name.trim().is_empty() {
                    "mashiro"
                } else {
                    name.trim()
                };
                if let Some(path) = json()
                    .set_file_name(format!("{name}.theme.json"))
                    .save_file()
                {
                    self.studio.message = files::export(&path, &self.prefs)
                        .map_or_else(|e| e, |_| "Тема сохранена в файл".into());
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
                            Ok(theme) => {
                                app.prefs.add_theme(theme);
                                let message =
                                    format!("Тема «{}» добавлена", app.prefs.theme_title());
                                app.studio.finish(app.try_save_prefs(), message);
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
                                app.studio.images = app.prefs.local_style.images();
                                app.prefs.store_theme();
                                app.studio.finish(app.try_save_prefs(), String::new());
                            }
                        }
                    },
                );
            }
        }
    }
}
impl Studio {
    pub(super) fn finish(&mut self, result: Result<(), String>, message: String) {
        self.message = result.map_or_else(|e| format!("Не удалось сохранить: {e}"), |_| message);
    }
}

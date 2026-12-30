use super::*;
mod install;
use install::Install;

impl Entry {
    fn apply(&self, prefs: &mut Prefs) {
        prefs.theme = self.id.clone();
        prefs.catalog_name = self.name.clone();
        prefs.catalog_palette = self.palette;
        prefs.catalog_volume = self.volume_display;
    }
}

#[derive(serde::Deserialize)]
struct Entry {
    id: String,
    name: String,
    description: String,
    #[serde(rename = "volumeDisplay")]
    volume_display: Option<studio::VolumeDisplay>,
    palette: ThemePalette,
}

#[derive(Default)]
pub(crate) struct ThemeCatalog {
    install: Option<Install>,
    entries: Vec<Entry>,
    loading: bool,
    error: Option<String>,
    loaded: bool,
}

async fn fetch() -> Result<Vec<Entry>, String> {
    let client = crate::network::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
        .map_err(|e| e.to_string())?;
    let mut response = client
        .get("https://themashiro.cv/api/v1/themes")
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|_| "Сервер тем недоступен")?;
    if response.status().as_u16() == 403
        || response
            .headers()
            .get("content-type")
            .is_some_and(|v| v.as_bytes().starts_with(b"text/html"))
    {
        return Err("Сайт ограничил доступ к каталогу тем".into());
    }
    if !response.status().is_success() {
        return Err(format!("Каталог недоступен · {}", response.status()));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        if bytes.len() + chunk.len() > 4 * 1024 * 1024 {
            return Err("Слишком большой каталог".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    decode_entries(&bytes)
}

fn builtins() -> Vec<Entry> {
    decode_entries(include_bytes!("builtin.json")).unwrap_or_default()
}

fn decode_entries(bytes: &[u8]) -> Result<Vec<Entry>, String> {
    let mut entries: Vec<Entry> =
        serde_json::from_slice(bytes).map_err(|_| "Неверный формат каталога тем")?;
    for entry in &mut entries {
        if !crate::theme_link::valid(&entry.id) {
            return Err("Некорректный идентификатор темы".into());
        }
        entry.id.insert_str(0, "catalog:");
    }
    Ok(entries)
}

impl App {
    pub(super) fn load_theme_catalog(&mut self) {
        if self.theme_catalog.entries.is_empty() {
            self.theme_catalog.entries = builtins();
        }
        self.theme_catalog.loading = true;
        self.task(fetch(), |app, result| {
            let catalog = &mut app.theme_catalog;
            catalog.loading = false;
            catalog.error = result.as_ref().err().cloned();
            if let Ok(entries) = result {
                catalog.entries = entries;
                catalog.loaded = true;
            }
        });
    }
}

impl ThemeCatalog {
    pub(super) fn show(&self, ui: &mut Ui, prefs: &mut Prefs, accent: Color32) -> (bool, bool) {
        ui.add_space(20.);
        let mut reload = false;
        ui.horizontal(|ui| {
            label(ui, "Каталог тем", 14., true, ink());
            if self.loading {
                ui.spinner();
            } else {
                reload = ui
                    .small_button(if self.loaded || self.error.is_some() {
                        "Обновить"
                    } else {
                        "Открыть"
                    })
                    .clicked();
            }
        });
        if let Some(error) = &self.error {
            ui.label(if self.loaded {
                "Не удалось обновить каталог. Показаны сохранённые темы."
            } else {
                "Каталог недоступен. Показаны встроенные темы."
            })
            .on_hover_text(error);
        } else if self.loaded && self.entries.is_empty() {
            ui.label("В каталоге пока нет тем.");
        }
        let options: Vec<_> = self
            .entries
            .iter()
            .map(|e| (e.id.as_str(), e.name.as_str(), e.palette))
            .collect();
        let mut changed = false;
        if !options.is_empty() {
            ui.add_space(8.);
            if let Some(key) = appearance::theme_grid(ui, &options, &prefs.theme, accent) {
                if let Some(entry) = self.entries.iter().find(|e| e.id == key) {
                    entry.apply(prefs);
                    changed = true;
                }
            }
        }
        if prefs.theme.starts_with("catalog:") {
            let mut active = format!("Выбрана тема «{}»", prefs.catalog_name);
            if let Some(entry) = self
                .entries
                .iter()
                .find(|e| e.id == prefs.theme && e.palette == prefs.catalog_palette)
            {
                active.push_str(&format!(" · {}", entry.description));
            }
            ui.label(active);
        }
        (changed, reload)
    }
}

#[test]
fn catalog_volume_is_independent_of_custom_and_standard_themes() {
    use studio::VolumeDisplay::*;
    let mut p = Prefs::default();
    p.show_volume_percent = false;
    let entry: Entry = serde_json::from_value(serde_json::json!({
        "name":"Test","description":"Test","id":"catalog:test",
        "palette":p.catalog_palette,"volumeDisplay":"both"
    }))
    .unwrap();
    entry.apply(&mut p);
    let mode = |p: &Prefs| p.volume_display(&p.local_style.design.layout.player.volume);
    assert_eq!(mode(&p), Both);
    p.theme = "custom".into();
    p.local_style.design.layout.player.volume.set_mode(Percent);
    assert_eq!(mode(&p), Percent);
    p.set_volume_percent(false);
    assert_eq!(mode(&p), Slider);
    p.theme = "black".into();
    assert_eq!(mode(&p), Slider);
    p.theme = "catalog:test".into();
    assert_eq!(mode(&p), Both);
}

#[test]
fn offline_catalog_has_valid_themes() {
    let entries = builtins();
    assert!(entries.iter().any(|e| e.id == "catalog:sakura"));
    assert!(decode_entries(b"<html>").is_err());
    let mut ids = std::collections::HashSet::new();
    assert!(entries.iter().all(|e| ids.insert(&e.id)));
}

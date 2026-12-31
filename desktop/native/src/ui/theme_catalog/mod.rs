//! Themes published on the website: browsing, installing and sharing.
use super::*;
mod install;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use crate::web_login::site_origin;
use install::Install;
use studio::{LocalStyle, OwnTheme, VolumeDisplay};

#[derive(Clone, serde::Deserialize)]
struct Entry {
    id: String,
    name: String,
    description: String,
    author: Option<String>,
    accent: Option<[u8; 3]>,
    #[serde(rename = "volumeDisplay")]
    volume_display: Option<VolumeDisplay>,
    palette: ThemePalette,
}
impl Entry {
    /// Selects the local copy, or makes one first. The theme keeps working offline.
    fn apply(&self, prefs: &mut Prefs) {
        if let Some(key) = prefs.installed(&self.id) {
            prefs.select_theme(&key);
            return;
        }
        let mut style = LocalStyle::standard();
        if let Some(mode) = self.volume_display {
            style.design.layout.player.volume.set_mode(mode);
        }
        prefs.add_theme(OwnTheme {
            name: self.name.clone(),
            description: self.description.clone(),
            source: self.id.clone(),
            palette: self.palette,
            accent: self.accent.unwrap_or(prefs.accent),
            style,
            ..Default::default()
        });
    }
    fn matches(&self, source: Source, query: &str) -> bool {
        let by_source = match source {
            Source::All => true,
            Source::Official => self.author.is_none(),
            Source::Community => self.author.is_some(),
        };
        let author = self.author.as_deref().unwrap_or("mashiro");
        by_source && format!("{} {author}", self.name).to_lowercase().contains(query)
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Source {
    #[default]
    All,
    Official,
    Community,
}

#[derive(Default)]
pub(crate) struct ThemeCatalog {
    install: Option<Install>,
    entries: Vec<Entry>,
    loading: bool,
    error: Option<String>,
    loaded: bool,
    query: String,
    source: Source,
}

async fn fetch() -> Result<Vec<Entry>, String> {
    let client = crate::network::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
        .map_err(|e| e.to_string())?;
    let mut response = client
        .get(format!("{}/api/v1/themes", site_origin()))
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|_| "Сайт с темами не отвечает. Проверь подключение к интернету.")?;
    if response.status().as_u16() == 403
        || response
            .headers()
            .get("content-type")
            .is_some_and(|v| v.as_bytes().starts_with(b"text/html"))
    {
        return Err("Сайт ограничил доступ к каталогу тем.".into());
    }
    if !response.status().is_success() {
        return Err(format!("Сайт ответил ошибкой {}.", response.status().as_u16()));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        if bytes.len() + chunk.len() > 4 * 1024 * 1024 {
            return Err("Слишком большой каталог.".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    decode_entries(&bytes)
}

fn decode_entries(bytes: &[u8]) -> Result<Vec<Entry>, String> {
    let entries: Vec<Entry> =
        serde_json::from_slice(bytes).map_err(|_| "Каталог пришёл в неизвестном формате.")?;
    if entries.iter().any(|entry| !crate::theme_link::valid(&entry.id)) {
        return Err("Каталог пришёл в неизвестном формате.".into());
    }
    Ok(entries)
}

/// Opens the website's theme editor with the current colours filled in.
/// They travel in the fragment, which browsers do not send to the server.
pub(super) fn publish_url(p: &Prefs) -> String {
    let palette = p.palette();
    let hex = |[r, g, b]: [u8; 3]| format!("#{r:02X}{g:02X}{b:02X}");
    let cut = |text: &str, limit| text.trim().chars().take(limit).collect::<String>();
    let theme = serde_json::json!({
        "name": cut(p.theme_title(), 24),
        "description": cut(p.own_theme().map_or("", |t| &t.description), 120),
        "accent": hex(p.accent),
        "volumeDisplay": p.design().layout.player.volume.mode(),
        "palette": {
            "background": hex(palette.background), "surface": hex(palette.surface),
            "raised": hex(palette.raised), "hover": hex(palette.hover), "text": hex(palette.text),
        },
    });
    format!("{}/theme/create#theme={}", site_origin(), URL_SAFE_NO_PAD.encode(theme.to_string()))
}

impl App {
    fn load_theme_catalog(&mut self) {
        self.theme_catalog.loading = true;
        self.task(fetch(), |app, result| {
            let catalog = &mut app.theme_catalog;
            catalog.loading = false;
            match result {
                Ok(entries) => {
                    catalog.entries = entries;
                    catalog.loaded = true;
                    catalog.error = None;
                }
                Err(error) => catalog.error = Some(error),
            }
        });
    }

    pub(super) fn catalog_tab(&mut self, ui: &mut Ui) {
        let c = &self.theme_catalog;
        if !c.loaded && !c.loading && c.error.is_none() {
            self.load_theme_catalog();
        }
        let c = &mut self.theme_catalog;
        let (mut reload, mut open) = (false, false);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8., 8.);
            field(ui, &mut c.query, "\u{e001}   Тема или автор", 240., false);
            segments(ui, &mut c.source, &[
                (Source::All, "Все"),
                (Source::Official, "От mashiro"),
                (Source::Community, "Сообщество"),
            ]);
            ui.add_enabled_ui(!c.loading, |ui| {
                reload = pill(ui, if c.loading { "Обновляем…" } else { "Обновить" }, false);
            });
            open = pill(ui, "Открыть сайт", false);
        });
        ui.add_space(12.);
        if let Some(error) = &c.error {
            error_text(ui, error);
            if !c.entries.is_empty() {
                note(ui, "Показаны темы, загруженные раньше.");
            }
            ui.add_space(8.);
        }
        let query = c.query.trim().to_lowercase();
        let shown: Vec<_> = c.entries.iter().filter(|e| e.matches(c.source, &query)).collect();
        let mut clicked = None;
        if c.loading && c.entries.is_empty() {
            ui.horizontal(|ui| {
                ui.spinner();
                note(ui, "Загружаем темы…");
            });
        } else if shown.is_empty() && c.loaded {
            note(ui, if c.entries.is_empty() {
                "В каталоге пока нет тем. Опубликуй первую из вкладки «Темы»."
            } else {
                "Ничего не нашлось. Попробуй другое название или автора."
            });
        } else {
            let cards: Vec<_> = shown
                .iter()
                .map(|e| {
                    (e.id.as_str(), e.name.as_str(), e.palette, e.accent.unwrap_or(self.prefs.accent))
                })
                .collect();
            let current = shown
                .iter()
                .find(|e| self.prefs.installed(&e.id).as_ref() == Some(&self.prefs.theme))
                .map_or("", |e| e.id.as_str());
            clicked = studio::theme_grid(ui, &cards, current)
                .and_then(|id| shown.iter().find(|e| e.id == id))
                .map(|e| (*e).clone());
        }
        if let Some(entry) = clicked {
            self.theme_catalog.install = Some(Install::Ready(entry));
        }
        if reload {
            self.load_theme_catalog();
        }
        if open {
            let _ = webbrowser::open(&format!("{}/theme", site_origin()));
        }
    }
}

#[test]
fn installed_theme_is_kept_once_and_brings_its_accent() {
    let entries = decode_entries(
        br##"[{"id":"night-sea","name":"Night","description":"Test","author":"Me","authorKey":"x",
        "accent":[1,2,3],"volumeDisplay":"percent",
        "palette":{"background":[9,9,9],"surface":[1,1,1],"raised":[2,2,2],"hover":[3,3,3],"text":[250,250,250]}},
        {"id":"sakura","name":"Sakura","description":"Test",
        "palette":{"background":[9,9,9],"surface":[1,1,1],"raised":[2,2,2],"hover":[3,3,3],"text":[250,250,250]}}]"##,
    )
    .unwrap();
    let mut p = Prefs::default();
    for _ in 0..2 {
        p.select_theme("nord");
        entries[0].apply(&mut p);
        assert_eq!((p.my_themes.len(), p.accent), (1, [1, 2, 3]));
        assert_eq!(p.palette().background, [9; 3]);
        assert!(p.design().layout.player.volume.mode() == VolumeDisplay::Percent);
    }
    // Themes the app already ships are not duplicated.
    entries[1].apply(&mut p);
    assert_eq!((p.theme.as_str(), p.my_themes.len()), ("sakura", 1));
    assert!(entries[0].matches(Source::Community, "me") && !entries[1].matches(Source::Community, ""));
    assert!(decode_entries(b"<html>").is_err());
}

#[test]
fn publish_link_carries_colours_in_the_fragment() {
    let mut p = Prefs::default();
    p.set_palette(ThemePalette::derived([1, 2, 3], [250; 3]));
    p.own_theme_mut().unwrap().name = "Очень длинное название моей темы".into();
    let url = publish_url(&p);
    let (page, data) = url.split_once("#theme=").unwrap();
    assert!(page.ends_with("/theme/create") && url.len() < 2000);
    let data: serde_json::Value =
        serde_json::from_slice(&URL_SAFE_NO_PAD.decode(data).unwrap()).unwrap();
    assert_eq!(data["palette"]["background"], "#010203");
    assert_eq!(data["volumeDisplay"], "both");
    assert_eq!(data["name"].as_str().unwrap().chars().count(), 24);
}

use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default, deny_unknown_fields)]
pub(in crate::ui) struct Images {
    logo: Option<String>,
    search: Option<String>,
    volume: Option<String>,
    wallpaper: Option<String>,
    play: Option<String>,
    knob: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Document {
    name: String,
    #[serde(default)]
    description: String,
    palette: ThemePalette,
    accent: Option<[u8; 3]>,
    #[serde(default)]
    design: Design,
    #[serde(default)]
    images: Images,
}

fn unpack(value: Option<String>, wallpaper: bool) -> Result<String, String> {
    let Some(value) = value else {
        return Ok(String::new());
    };
    let bytes = STANDARD
        .decode(value)
        .map_err(|_| "Изображение в файле темы повреждено")?;
    media::decode(&bytes, wallpaper)?;
    media::store(&bytes)
}

impl Images {
    pub(in crate::ui) fn unpack(self) -> Result<LocalStyle, String> {
        Ok(LocalStyle {
            wallpaper: unpack(self.wallpaper, true)?,
            play: unpack(self.play, false)?,
            knob: unpack(self.knob, false)?,
            logo: unpack(self.logo, false)?,
            search: unpack(self.search, false)?,
            volume: unpack(self.volume, false)?,
            ..Default::default()
        })
    }
}

pub fn import(path: &Path) -> Result<OwnTheme, String> {
    let bytes = media::read(path, 66 * 1024 * 1024)?;
    let mut json: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| {
        format!(
            "Файл темы повреждён: строка {}, столбец {}",
            e.line(),
            e.column()
        )
    })?;
    for key in ["background", "surface", "raised", "hover", "text"] {
        let color = json
            .get_mut("palette")
            .and_then(|v| v.get_mut(key))
            .ok_or_else(|| format!("В файле темы нет цвета {key}"))?;
        if let Some(text) = color.as_str() {
            let hex = text.strip_prefix('#').ok_or("Ожидается #RRGGBB")?;
            let rgb = hex::decode(hex).map_err(|_| "Ожидается #RRGGBB")?;
            *color = serde_json::json!(rgb);
        }
    }
    let doc: Document =
        serde_json::from_value(json).map_err(|_| "Проверьте поля и значения в файле темы")?;
    doc.design.validate()?;
    let mut design = doc.design;
    let volume = &mut design.layout.player.volume;
    volume.set_mode(volume.mode());
    if doc.name.len() > 256 || doc.description.len() > 1024 {
        return Err("Слишком длинное название или описание".into());
    }
    Ok(OwnTheme {
        name: doc.name,
        description: doc.description,
        palette: doc.palette,
        accent: doc.accent.unwrap_or(DEFAULT_THEME.accent),
        style: LocalStyle {
            design,
            ..doc.images.unpack()?
        },
        ..Default::default()
    })
}

fn pack(key: &str) -> Result<Option<String>, String> {
    if key.is_empty() {
        return Ok(None);
    }
    Ok(Some(STANDARD.encode(media::bytes(key)?)))
}

fn document(prefs: &Prefs) -> Result<Document, String> {
    let local = &prefs.local_style;
    let doc = Document {
        name: prefs.theme_title().into(),
        description: prefs
            .own_theme()
            .map(|t| t.description.clone())
            .unwrap_or_default(),
        palette: prefs.palette(),
        accent: Some(prefs.accent),
        design: local.design.clone(),
        images: Images {
            logo: pack(&local.logo)?,
            search: pack(&local.search)?,
            volume: pack(&local.volume)?,
            wallpaper: pack(&local.wallpaper)?,
            play: pack(&local.play)?,
            knob: pack(&local.knob)?,
        },
    };
    Ok(doc)
}

pub(in crate::ui) fn draft(prefs: &Prefs) -> Result<Vec<u8>, String> {
    let mut doc = document(prefs)?;
    doc.name = doc.name.chars().take(24).collect();
    doc.description = doc.description.chars().take(120).collect();
    serde_json::to_vec(&doc).map_err(|e| e.to_string())
}

pub fn export(path: &Path, prefs: &Prefs) -> Result<(), String> {
    let doc = document(prefs)?;
    let mut file = tempfile::NamedTempFile::new_in(path.parent().ok_or("Выберите папку")?)
        .map_err(|e| e.to_string())?;
    serde_json::to_writer_pretty(&mut file, &doc).map_err(|e| e.to_string())?;
    file.persist(path).map_err(|e| e.error.to_string())?;
    Ok(())
}

#[test]
fn volume_modes_round_trip_and_old_files_still_load() {
    use super::VolumeDisplay::*;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.theme.json");
    let mut prefs = Prefs::default();
    prefs.local_style.design.layout.player.height = Some(60);
    for mode in [Slider, Percent, Both] {
        prefs.local_style.design.layout.player.volume.set_mode(mode);
        export(&path, &prefs).unwrap();
        let data = import(&path).unwrap();
        assert_eq!(data.style.design.layout.player.height, Some(60));
        assert_eq!(data.style.design.layout.player.volume.mode(), mode);
    }
    let mut old: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    old["design"]["layout"]["player"]["volume"] = serde_json::json!({"percent":true});
    std::fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
    assert_eq!(
        import(&path)
            .unwrap()
            .style
            .design
            .layout
            .player
            .volume
            .mode(),
        Percent
    );
}

#[test]
fn imported_theme_joins_the_list_and_bad_files_change_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.json");
    let mut source = Prefs::default();
    source.set_palette(ThemePalette::derived([12, 19, 44], [240; 3]));
    source.own_theme_mut().unwrap().name = "Сумерки".into();
    source.accent = [4, 100, 200];
    source.local_style.design.shape = Shape::Arc;
    let player = &mut source.local_style.design.layout.player;
    player.items.swap(5, 7);
    player.items[4].hidden = true;
    export(&path, &source).unwrap();

    let mut p = Prefs::default();
    for name in ["Сумерки", "Сумерки 2"] {
        p.add_theme(import(&path).unwrap());
        assert_eq!((p.theme_title(), p.accent), (name, source.accent));
        assert!(p.palette() == source.palette() && p.local_style == source.local_style);
    }
    let restored: Prefs = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
    assert!(restored.my_themes == p.my_themes);
    std::fs::write(&path, b"{bad").unwrap();
    assert!(import(&path).is_err_and(|e| e.contains("строка 1")));
}

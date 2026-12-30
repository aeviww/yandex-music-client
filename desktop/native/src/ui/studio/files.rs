use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Images {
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

pub struct Imported {
    pub palette: ThemePalette,
    pub accent: Option<[u8; 3]>,
    pub style: LocalStyle,
    pub name: String,
    pub description: String,
    pub clips: Clips,
}

fn unpack(value: Option<String>, wallpaper: bool) -> Result<(String, Option<media::Clip>), String> {
    let Some(value) = value else {
        return Ok(Default::default());
    };
    let bytes = STANDARD
        .decode(value)
        .map_err(|_| "Неверный Base64 в images")?;
    let clip = media::decode(&bytes, wallpaper)?;
    Ok((media::store(&bytes)?, Some(clip)))
}

pub fn import(path: &Path) -> Result<Imported, String> {
    let bytes = media::read(path, 66 * 1024 * 1024)?;
    let mut json: serde_json::Value = serde_json::from_slice(&bytes)
        .map_err(|e| format!("Ошибка JSON в строке {}, столбец {}", e.line(), e.column()))?;
    for key in ["background", "surface", "raised", "hover", "text"] {
        let color = json
            .get_mut("palette")
            .and_then(|v| v.get_mut(key))
            .ok_or_else(|| format!("Нет цвета {key}"))?;
        if let Some(text) = color.as_str() {
            let hex = text.strip_prefix('#').ok_or("Ожидается #RRGGBB")?;
            let rgb = hex::decode(hex).map_err(|_| "Ожидается #RRGGBB")?;
            *color = serde_json::json!(rgb);
        }
    }
    let doc: Document =
        serde_json::from_value(json).map_err(|_| "Проверьте поля и значения в файле темы")?;
    doc.design.validate()?;
    if doc.name.len() > 256 || doc.description.len() > 1024 {
        return Err("Слишком длинное название или описание".into());
    }
    let (wallpaper, bg) = unpack(doc.images.wallpaper, true)?;
    let (play, button) = unpack(doc.images.play, false)?;
    let (knob, marker) = unpack(doc.images.knob, false)?;
    let (logo, logo_clip) = unpack(doc.images.logo, false)?;
    let (search, search_clip) = unpack(doc.images.search, false)?;
    let (volume, volume_clip) = unpack(doc.images.volume, false)?;
    Ok(Imported {
        palette: doc.palette,
        accent: doc.accent,
        name: doc.name,
        description: doc.description,
        style: LocalStyle {
            design: doc.design,
            logo,
            search,
            volume,
            wallpaper,
            play,
            knob,
        },
        clips: Clips {
            background: bg,
            logo: logo_clip,
            search: search_clip,
            volume: volume_clip,
            button,
            marker,
        },
    })
}

fn pack(key: &str) -> Result<Option<String>, String> {
    if key.is_empty() {
        return Ok(None);
    }
    Ok(Some(STANDARD.encode(media::bytes(key)?)))
}

pub fn export(path: &Path, prefs: &Prefs) -> Result<(), String> {
    let local = &prefs.local_style;
    let doc = Document {
        name: prefs.design_name.clone(),
        description: prefs.design_description.clone(),
        palette: prefs.custom_palette,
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
    for mode in [Slider, Percent, Both] {
        prefs.local_style.design.layout.player.volume.set_mode(mode);
        export(&path, &prefs).unwrap();
        let data = import(&path).unwrap();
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

use super::*;
use ::image::{AnimationDecoder, DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use sha2::{Digest, Sha256};
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

pub const MAX_BYTES: usize = 8 * 1024 * 1024;

pub fn read(path: &Path, limit: usize) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > limit {
        return Err("Слишком большой файл темы или изображения".into());
    }
    Ok(bytes)
}

fn path(key: &str) -> Result<PathBuf, String> {
    if key.len() != 64 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Повреждён идентификатор изображения".into());
    }
    Ok(prefs_path()
        .ok_or("Нет папки настроек")?
        .with_file_name("theme-assets")
        .join(key))
}

pub fn bundled(key: &str) -> Option<&'static [u8]> {
    match key {
        "snow" => Some(include_bytes!("wallpapers/snow.webp")),
        "orbit" => Some(include_bytes!("wallpapers/orbit.webp")),
        "petals" => Some(include_bytes!("wallpapers/petals.webp")),
        "rain" => Some(include_bytes!("wallpapers/rain.webp")),
        "fireflies" => Some(include_bytes!("wallpapers/fireflies.webp")),
        _ => None,
    }
}

pub fn bytes(key: &str) -> Result<Vec<u8>, String> {
    if let Some(data) = bundled(key) {
        return Ok(data.to_vec());
    }
    let data = read(&path(key)?, MAX_BYTES)?;
    if hex::encode(Sha256::digest(&data)) != key {
        return Err("Файл изображения повреждён".into());
    }
    Ok(data)
}

pub fn store(data: &[u8]) -> Result<String, String> {
    use std::io::Write;
    let key = hex::encode(Sha256::digest(data));
    let target = path(&key)?;
    let dir = target.parent().unwrap();
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut temp = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    temp.write_all(data).map_err(|e| e.to_string())?;
    temp.persist(target).map_err(|e| e.to_string())?;
    Ok(key)
}

pub struct Clip {
    frames: Vec<(u64, ColorImage)>,
    texture: Option<(usize, TextureHandle)>,
    blurred: std::collections::HashMap<u8, (usize, TextureHandle)>,
}
impl Clip {
    pub fn texture(&mut self, ctx: &Context, motion: bool) -> TextureId {
        let t = if motion && self.frames.len() > 1 {
            (ctx.input(|i| i.time) * 1000.) as u64 % self.frames.last().unwrap().0
        } else {
            0
        };
        let index = self.frames.partition_point(|(end, _)| *end <= t);
        let (end, frame) = &self.frames[index];
        if motion && self.frames.len() > 1 {
            ctx.request_repaint_after(Duration::from_millis(end - t));
        }
        let (old, texture) = self.texture.get_or_insert_with(|| {
            (
                index,
                ctx.load_texture("theme", frame.clone(), Default::default()),
            )
        });
        if *old != index {
            texture.set(frame.clone(), Default::default());
            *old = index;
        }
        texture.id()
    }

    pub fn background(&mut self, ui: &Ui, rect: Rect, opacity: u8, motion: bool) {
        let size = self.frames[0].1.size;
        let ratio = rect.aspect_ratio() / (size[0] as f32 / size[1] as f32);
        let uv = Rect::from_center_size(pos2(0.5, 0.5), vec2(ratio.min(1.), (1. / ratio).min(1.)));
        ui.painter().image(
            self.texture(ui.ctx(), motion),
            rect,
            uv,
            Color32::from_white_alpha((opacity as f32 * 2.55).round() as u8),
        );
    }
}

pub fn decode(bytes: &[u8], wallpaper: bool) -> Result<Clip, String> {
    if bytes.len() > MAX_BYTES {
        return Err("Изображение больше 8 МБ".into());
    }
    let format = ::image::guess_format(bytes).map_err(|_| "Неизвестный формат изображения")?;
    let reader = ImageReader::with_format(Cursor::new(bytes), format);
    let (w, h) = reader.into_dimensions().map_err(|e| e.to_string())?;
    let area = u64::from(w) * u64::from(h);
    if area == 0 || area > 16_777_216 || w.max(h) > 8192 {
        return Err("Недопустимый размер изображения".into());
    }
    let mut frames = Vec::new();
    let mut elapsed = 0;
    let limit = if wallpaper { 2560 } else { 192 };
    let mut push = |img: DynamicImage, ms: u64| {
        let img = if img.width().max(img.height()) > limit {
            img.thumbnail(limit, limit)
        } else {
            img
        };
        elapsed += ms.max(20);
        frames.push((elapsed, pixels(img)));
    };
    match format {
        ImageFormat::Gif => {
            let gif = ::image::codecs::gif::GifDecoder::new(Cursor::new(bytes))
                .map_err(|e| e.to_string())?;
            if gif.dimensions() != (w, h) {
                return Err("Повреждён GIF".into());
            }
            for (i, frame) in gif.into_frames().enumerate() {
                if i >= 240
                    || (i as u64 + 1) * area > if wallpaper { 16_777_216 } else { 32_000_000 }
                {
                    return Err("Слишком длинная GIF. Уменьшите разрешение или число кадров".into());
                }
                let frame = frame.map_err(|e| e.to_string())?;
                let (n, d) = frame.delay().numer_denom_ms();
                push(
                    DynamicImage::ImageRgba8(frame.into_buffer()),
                    u64::from(n / d.max(1)),
                );
            }
        }
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP => {
            push(
                ::image::load_from_memory_with_format(bytes, format).map_err(|e| e.to_string())?,
                100,
            );
        }
        _ => return Err("Выберите PNG, JPEG, WebP или GIF".into()),
    }
    if frames.is_empty() {
        return Err("Нет кадров".into());
    }
    Ok(Clip {
        frames,
        texture: None,
        blurred: Default::default(),
    })
}

impl Clip {
    pub fn glass(&mut self, ui: &Ui, r: Rect, blur: u8, radius: u8, motion: bool) {
        let mut id = self.texture(ui.ctx(), motion);
        let index = self.texture.as_ref().unwrap().0;
        let frame = &self.frames[index].1;
        let [w, h] = frame.size;
        if blur > 0 {
            if self.blurred.len() >= 4 && !self.blurred.contains_key(&blur) {
                self.blurred.clear();
            }
            if !self.blurred.get(&blur).is_some_and(|(i, _)| *i == index) {
                // Sample a bounded thumbnail even for large animated backgrounds.
                let scale = (w.max(h) as f32 / 192.).max(1.);
                let small = ::image::RgbaImage::from_fn(
                    ((w as f32 / scale) as u32).max(1),
                    ((h as f32 / scale) as u32).max(1),
                    |x, y| {
                        ::image::Rgba(
                            frame[((x as f32 * scale) as usize, (y as f32 * scale) as usize)]
                                .to_array(),
                        )
                    },
                );
                let result = ::image::imageops::blur(&small, blur as f32 / 5.);
                let data = ColorImage::from_rgba_premultiplied(
                    [result.width() as _, result.height() as _],
                    result.as_raw(),
                );
                self.blurred.insert(
                    blur,
                    (
                        index,
                        ui.ctx().load_texture("glass", data, Default::default()),
                    ),
                );
            }
            id = self.blurred[&blur].1.id();
        }
        let screen = ui.ctx().screen_rect();
        let ratio = screen.aspect_ratio() / (w as f32 / h as f32);
        let uv = Rect::from_center_size(pos2(0.5, 0.5), vec2(ratio.min(1.), (1. / ratio).min(1.)));
        Image::new((id, r.size()))
            .uv(egui::emath::RectTransform::from_to(screen, uv).transform_rect(r))
            .corner_radius(radius)
            .paint_at(ui, r);
    }
}

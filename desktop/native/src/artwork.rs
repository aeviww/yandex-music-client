use super::*;
use network::CheckedRequest;
use std::io::{Read, Write};
use std::process::{Command, Stdio};

#[derive(Default)]
pub struct Background {
    poster: Option<(String, u32)>,
    pixels: Option<Arc<ColorImage>>,
    blurred: Option<TextureHandle>,
    video: Option<String>,
    frames: Option<mpsc::Receiver<ColorImage>>,
    texture: Option<TextureHandle>,
    started: f64,
}

// Only send checked media bytes to the decoder. Never pass a server-controlled URL to FFmpeg.
async fn video_bytes(api: &Yandex, id: &str, url: Option<String>) -> Option<Vec<u8>> {
    let url = match url.filter(|v| !v.is_empty()) {
        Some(v) => v,
        None => {
            let tracks = api
                .get_result(&format!("/tracks?track-ids={id}"))
                .await
                .ok()?;
            let track = &tracks[0];
            track["backgroundVideoUri"]
                .as_str()
                .filter(|s| !s.is_empty())
                .or_else(|| track["albums"][0]["backgroundVideoUrl"].as_str())?
                .to_owned()
        }
    };
    let uri = format!(
        "https://{}",
        url.split_once("//").map_or(url.as_str(), |(_, s)| s)
    );
    let mut response = api
        .http
        .get(uri)
        .send_checked("Видеообложка")
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if bytes.len() + chunk.len() > 32 * 1024 * 1024 {
            return None;
        }
        bytes.extend_from_slice(&chunk);
    }
    Some(bytes)
}
struct DecoderCache(std::path::PathBuf);
impl Drop for DecoderCache {
    fn drop(&mut self) {
        if let Ok(files) = std::fs::read_dir(&self.0) {
            for item in files.flatten() {
                if item.file_name().to_string_lossy().starts_with("ffcache") {
                    let _ = std::fs::remove_file(item.path());
                }
            }
        }
        let _ = std::fs::remove_dir(&self.0);
    }
}
fn decode(
    data: Arc<Vec<u8>>,
    tx: mpsc::SyncSender<ColorImage>,
    ctx: Context,
) -> std::io::Result<()> {
    const SIZE: usize = 640;
    loop {
        // On Windows a stopped cache:pipe decoder may leave its cache file behind.
        let dir =
            std::env::temp_dir().join(format!("mashiro-video-{:032x}", rand::random::<u128>()));
        std::fs::create_dir(&dir)?;
        let cache = DecoderCache(dir);
        let mut cmd = Command::new("ffmpeg");
        cmd.current_dir(&cache.0);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd
            .args([
                "-v",
                "error",
                "-threads",
                "2",
                "-protocol_whitelist",
                "cache,pipe",
                "-format_whitelist",
                "mov,mp4,m4a,3gp,3g2,mj2,matroska,webm",
                "-read_ahead_limit",
                "-1",
                "-i",
                "cache:pipe:0",
                "-an",
                "-sn",
                "-dn",
                "-vf",
                "fps=24,scale=640:640:force_original_aspect_ratio=increase,crop=640:640",
                "-pix_fmt",
                "rgba",
                "-f",
                "rawvideo",
                "pipe:1",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut input = child.stdin.take().unwrap();
        let bytes = data.clone();
        let writer = std::thread::spawn(move || input.write_all(&bytes));
        let mut output = child.stdout.take().unwrap();
        let mut buf = vec![0; SIZE * SIZE * 4];
        let mut count = 0;
        let mut stopped = false;
        while output.read_exact(&mut buf).is_ok() {
            let start = std::time::Instant::now();
            if tx
                .send(ColorImage::from_rgba_unmultiplied([SIZE, SIZE], &buf))
                .is_err()
            {
                stopped = true;
                let _ = child.kill();
                break;
            }
            count += 1;
            ctx.request_repaint();
            std::thread::sleep(Duration::from_secs_f64(1. / 24.).saturating_sub(start.elapsed()));
        }
        let status = child.wait()?;
        let _ = writer.join();
        if stopped || !status.success() || count == 0 {
            return Ok(());
        }
    }
}
impl App {
    pub(crate) fn lyrics_backdrop(&mut self, ui: &Ui, t: &TrackDto) {
        let rect = ui.max_rect();
        let style = &self.prefs.text;
        let opacity = style.opacity / 100. * 0.65;
        if style.backdrop != 0 {
            self.view.artwork = Background::default();
            if style.backdrop == 1 {
                let mut mesh = Mesh::default();
                for y in 0..=24 {
                    for x in 0..=32 {
                        let u = x as f32 / 32.;
                        let v = y as f32 / 24.;
                        let a = (1. - ((u - 0.12) / 1.2).hypot(v / 0.9) / 0.62).max(0.) * 0.55;
                        let b = (1. - ((1. - u) / 1.1).hypot((1. - v) / 0.8) / 0.58).max(0.) * 0.32;
                        mesh.colored_vertex(
                            rect.min + rect.size() * vec2(u, v),
                            self.accent().gamma_multiply(opacity * (a + b)),
                        );
                        if x > 0 && y > 0 {
                            let k = y * 33 + x;
                            mesh.add_triangle(k - 34, k - 33, k);
                            mesh.add_triangle(k - 34, k, k - 1);
                        }
                    }
                }
                ui.painter().add(Shape::mesh(mesh));
            }
            return;
        }
        let now = ui.input(|i| i.time);
        let moving = style.animated && self.prefs.motion && self.playing();
        let blur = style.blur;
        let url = t.cover_url_large.as_ref().or(t.cover_url.as_ref());
        let key = url.map(|s| (s.clone(), (blur * 320. / rect.width()).round() as u32));
        let bg = &mut self.view.artwork;
        if bg.poster != key {
            if bg.poster.as_ref().map(|p| &p.0) != key.as_ref().map(|p| &p.0) {
                bg.started = now;
                bg.pixels = None;
            }
            bg.blurred = None;
            bg.poster = key.clone();
            if let Some((path, radius)) = key.filter(|(_, r)| *r > 0) {
                let api = self.api.clone();
                let cached = bg.pixels.clone();
                self.task(
                    async move {
                        let img = match cached {
                            Some(v) => v,
                            None => {
                                let cover = crate::image_cache::load(&api, &path, 320).await?;
                                Arc::new(cover.image)
                            }
                        };
                        let raw: Vec<u8> = img.pixels.iter().flat_map(|p| p.to_array()).collect();
                        let mut rgba =
                            image::RgbaImage::from_raw(img.width() as _, img.height() as _, raw)
                                .unwrap();
                        for pixel in rgba.pixels_mut() {
                            let l = 0.213 * pixel[0] as f32
                                + 0.715 * pixel[1] as f32
                                + 0.072 * pixel[2] as f32;
                            for c in &mut pixel.0[..3] {
                                *c = (l + (*c as f32 - l) * 1.45) as u8;
                            }
                        }
                        Ok((
                            (path, radius),
                            img,
                            pixels(image::DynamicImage::ImageRgba8(rgba).blur(radius as f32)),
                        ))
                    },
                    |a, result| {
                        if let Ok((key, original, img)) = result {
                            if a.view.artwork.poster.as_ref() == Some(&key) {
                                a.view.artwork.pixels = Some(original);
                                a.view.artwork.blurred = Some(a.ctx.load_texture(
                                    "backdrop",
                                    img,
                                    TextureOptions::LINEAR,
                                ));
                            }
                        }
                    },
                );
            }
        }
        let bg = &mut self.view.artwork;
        let id = (style.animated
            && self.prefs.motion
            && (moving || bg.video.as_ref() == Some(&t.id))
            && !t.id.is_empty()
            && t.id.bytes().all(|b| b.is_ascii_digit()))
        .then(|| t.id.clone());
        if bg.video != id {
            bg.video = id.clone();
            bg.frames = None;
            bg.texture = None;
            if let Some(id) = id {
                let (tx, rx) = mpsc::sync_channel(1);
                bg.frames = Some(rx);
                let api = self.api.clone();
                let ctx = self.ctx.clone();
                let url = t.video_url.clone();
                tokio::spawn(async move {
                    if let Some(bytes) = video_bytes(&api, &id, url).await {
                        tokio::task::spawn_blocking(move || decode(Arc::new(bytes), tx, ctx));
                    }
                });
            }
        }
        if moving {
            if let Some(rx) = &bg.frames {
                match rx.try_recv() {
                    Ok(frame) => {
                        if let Some(tex) = &mut bg.texture {
                            tex.set(frame, TextureOptions::LINEAR)
                        } else {
                            bg.texture = Some(ui.ctx().load_texture(
                                "video",
                                frame,
                                TextureOptions::LINEAR,
                            ))
                        }
                    }
                    Err(mpsc::TryRecvError::Disconnected) => {
                        bg.texture = None;
                        bg.frames = None;
                    }
                    _ => {}
                }
            }
        }
        let video = bg.texture.is_some();
        let pan = if moving && !video {
            ui.ctx().request_repaint_after(Duration::from_millis(33));
            (1. - ((now - bg.started) * std::f64::consts::PI / 17.).cos()) as f32 * 0.5
        } else {
            0.
        };
        let (scale, shift, alpha) = if video {
            (1., Vec2::ZERO, 0.8 * 0.65)
        } else if moving {
            (
                1.32 + pan * 0.23,
                vec2(-0.07 + 0.15 * pan, -0.04 + 0.09 * pan),
                opacity,
            )
        } else {
            (1.25, Vec2::ZERO, opacity)
        };
        let tex = bg
            .texture
            .as_ref()
            .or(bg.blurred.as_ref())
            .map(TextureHandle::id)
            .or_else(|| url.and_then(|s| self.art(s)));
        if let Some(tex) = tex {
            let size = rect.size() / rect.width().max(rect.height()) / scale;
            let uv = Rect::from_center_size(pos2(0.5, 0.5) - shift, size);
            ui.painter()
                .image(tex, rect, uv, Color32::WHITE.gamma_multiply(alpha));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires FFmpeg on PATH"]
    fn decodes_and_loops_silent_cover() {
        let clip = Command::new("ffmpeg")
            .args([
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=96x96:rate=24:duration=0.25",
                "-movflags",
                "frag_keyframe+empty_moov",
                "-c:v",
                "mpeg4",
                "-f",
                "mp4",
                "pipe:1",
            ])
            .output()
            .unwrap();
        assert!(clip.status.success());
        let (tx, rx) = mpsc::sync_channel(1);
        let worker =
            std::thread::spawn(move || decode(Arc::new(clip.stdout), tx, Context::default()));
        let frames: Vec<_> = (0..8)
            .map(|_| rx.recv_timeout(Duration::from_secs(5)).unwrap())
            .collect();
        assert_eq!(frames[0].size, [640, 640]);
        assert_ne!(frames[0].pixels, frames[1].pixels);
        assert_eq!(frames[0].pixels, frames[6].pixels);
        drop(rx);
        worker.join().unwrap().unwrap();
    }
}

use super::*;
use screencapturekit::prelude::*;
use std::sync::atomic::AtomicU32;

struct Peak(Arc<AtomicU32>);

impl SCStreamOutputTrait for Peak {
    fn did_output_sample_buffer(&self, sample: CMSampleBuffer, _: SCStreamOutputType) {
        if let Ok(buffers) = sample.audio_buffer_list() {
            let mut peak = 0f32;
            for buffer in &buffers {
                for bytes in buffer.data().chunks_exact(4) {
                    peak = peak.max(f32::from_le_bytes(bytes.try_into().unwrap()).abs());
                }
            }
            self.0.fetch_max(peak.min(1.).to_bits(), Relaxed);
        }
    }
}

pub struct Backend {
    stream: Option<SCStream>,
    peak: Arc<AtomicU32>,
    apps: Vec<String>,
    pids: Vec<i32>,
    selection: Option<Settings>,
    heard: Vec<String>,
    refresh: Instant,
    error: Option<String>,
}
impl Drop for Backend {
    fn drop(&mut self) {
        self.stop();
    }
}
impl Backend {
    pub fn new() -> Option<Self> {
        Some(Self {
            stream: None,
            peak: Arc::default(),
            apps: vec![],
            pids: vec![],
            selection: None,
            heard: vec![],
            refresh: Instant::now(),
            error: None,
        })
    }
    fn stop(&mut self) {
        if let Some(stream) = self.stream.take() {
            let _ = stream.stop_capture();
        }
        self.peak = Arc::default();
    }
    fn refresh_sources(&mut self) -> Result<(), String> {
        let cfg = self.selection.clone().unwrap_or_default();
        let content = SCShareableContent::get().map_err(|_| "Нет доступа к системному звуку")?;
        let display = content
            .displays()
            .into_iter()
            .next()
            .ok_or("Нет активного дисплея")?;
        let apps = content.applications();
        self.apps = apps
            .iter()
            .filter(|a| a.process_id() != std::process::id() as i32)
            .map(|a| a.application_name())
            .filter(|n| !n.is_empty())
            .collect();
        self.apps.sort();
        self.apps.dedup();
        let selected: Vec<_> = apps
            .iter()
            .filter(|a| {
                a.process_id() != std::process::id() as i32
                    && cfg.listens_to(&a.application_name())
            })
            .collect();
        self.heard = selected.iter().map(|app| app.application_name()).collect();
        let pids = selected
            .iter()
            .map(|app| app.process_id())
            .collect::<Vec<_>>();
        if self.stream.is_some() && self.pids == pids {
            return Ok(());
        }
        self.stop();
        self.pids = pids;
        let output = !selected.is_empty();
        if !output && !cfg.microphone {
            return Ok(());
        }
        let filter = SCContentFilter::create()
            .with_display(&display)
            .with_including_applications(&selected, &[])
            .build()
            .map_err(|e| e.to_string())?;
        let mut config = SCStreamConfiguration::new()
            .with_width(2)
            .with_height(2)
            .with_captures_audio(output)
            .with_excludes_current_process_audio(true);
        if cfg.microphone {
            config = config
                .with_captures_microphone(true)
                .map_err(|_| "Для микрофона нужна macOS 15 или новее")?;
        }
        let mut stream = SCStream::new(&filter, &config).map_err(|e| e.to_string())?;
        // Only audio callbacks are registered. No video or audio data is retained.
        if output {
            stream
                .add_output_handler(Peak(self.peak.clone()), SCStreamOutputType::Audio)
                .map_err(|e| e.to_string())?;
        }
        if cfg.microphone {
            stream
                .add_output_handler(Peak(self.peak.clone()), SCStreamOutputType::Microphone)
                .map_err(|e| e.to_string())?;
        }
        stream.start_capture().map_err(|e| e.to_string())?;
        self.stream = Some(stream);
        Ok(())
    }
    pub fn sample(&mut self, cfg: &Settings, out: &mut Status) -> bool {
        let changed = self.selection.as_ref().is_none_or(|old| {
            (old.listen_app, old.any_app, &old.applications, old.microphone)
                != (cfg.listen_app, cfg.any_app, &cfg.applications, cfg.microphone)
        });
        if changed {
            self.stop();
            self.selection = Some(cfg.clone());
            self.refresh = Instant::now();
        }
        if !cfg.listen_app && !cfg.microphone {
            return true;
        }
        if Instant::now() >= self.refresh {
            self.error = self.refresh_sources().err();
            self.refresh =
                Instant::now() + Duration::from_secs(if self.error.is_some() { 15 } else { 3 });
        }
        // One capture stream mixes all chosen programs, so they share the level.
        let peak = f32::from_bits(self.peak.swap(0, Relaxed));
        out.applications = self
            .apps
            .iter()
            .map(|name| (name.clone(), if self.heard.contains(name) { peak } else { 0. }))
            .collect();
        out.microphone = peak;
        out.error = self.error.clone();
        true
    }
}

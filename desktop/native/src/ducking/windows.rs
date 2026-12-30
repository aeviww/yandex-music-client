use super::*;
use windows::{
    core::{Interface, PWSTR},
    Win32::{
        Foundation::CloseHandle,
        Media::Audio::{Endpoints::IAudioMeterInformation, *},
        System::{Com::*, Threading::*},
    },
};

pub struct Backend {
    devices: IMMDeviceEnumerator,
    meters: Vec<(String, IAudioMeterInformation)>,
    mic: Option<IAudioMeterInformation>,
    refresh: Instant,
    _com: Com,
}
struct Com;
impl Drop for Com {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
fn process_name(pid: u32) -> Option<String> {
    if pid == std::process::id() || pid == 0 {
        return None;
    }
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut path = [0u16; 1024];
        let mut size = path.len() as u32;
        let result = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_FORMAT(0),
            PWSTR(path.as_mut_ptr()),
            &mut size,
        );
        let _ = CloseHandle(handle);
        result.ok()?;
        let path = String::from_utf16_lossy(&path[..size as usize]);
        Some(
            std::path::Path::new(&path)
                .file_stem()?
                .to_string_lossy()
                .into_owned(),
        )
    }
}
impl Backend {
    pub fn new() -> Option<Self> {
        // All COM objects are created, polled and released on the monitor thread.
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok().ok()?;
            let com = Com;
            let devices = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            Some(Self {
                devices,
                meters: Vec::new(),
                mic: None,
                refresh: Instant::now(),
                _com: com,
            })
        }
    }
    unsafe fn sessions(&mut self, device: IMMDevice) -> windows::core::Result<()> {
        let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
        let sessions = manager.GetSessionEnumerator()?;
        for i in 0..sessions.GetCount()? {
            let Ok(control) = sessions
                .GetSession(i)
                .and_then(|s| s.cast::<IAudioSessionControl2>())
            else {
                continue;
            };
            let Some(name) = control.GetProcessId().ok().and_then(process_name) else {
                continue;
            };
            if let Ok(meter) = control.cast::<IAudioMeterInformation>() {
                self.meters.push((name, meter));
            }
        }
        Ok(())
    }
    pub fn sample(&mut self, cfg: &Settings, out: &mut Status) -> bool {
        unsafe {
            if Instant::now() >= self.refresh || !cfg.microphone && self.mic.is_some() {
                self.refresh = Instant::now() + Duration::from_secs(1);
                self.meters.clear();
                if let Ok(devices) = self
                    .devices
                    .EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)
                {
                    for i in 0..devices.GetCount().unwrap_or_default() {
                        if let Ok(device) = devices.Item(i) {
                            let _ = self.sessions(device);
                        }
                    }
                }
                self.mic = if cfg.microphone {
                    self.devices
                        .GetDefaultAudioEndpoint(eCapture, eCommunications)
                        .and_then(|d| d.Activate(CLSCTX_ALL, None))
                        .ok()
                } else {
                    None
                };
            }
            for (name, meter) in &self.meters {
                out.applications.push(name.clone());
                if cfg.listen_app && matches_app(name, &cfg.application) {
                    out.peak = out.peak.max(meter.GetPeakValue().unwrap_or(0.));
                }
            }
            out.applications.sort();
            out.applications.dedup();
            if cfg.microphone {
                if let Some(peak) = self.mic.as_ref().and_then(|m| m.GetPeakValue().ok()) {
                    out.peak = out.peak.max(peak);
                } else {
                    out.error = Some("Микрофон недоступен".into());
                }
            }
        }
        true
    }
}

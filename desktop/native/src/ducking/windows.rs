use super::*;
use windows::{
    core::{Interface, PWSTR},
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Foundation::CloseHandle,
        Media::Audio::{Endpoints::IAudioMeterInformation, *},
        System::{Com::*, Threading::*},
    },
};

pub struct Backend {
    devices: IMMDeviceEnumerator,
    meters: Vec<(String, IAudioMeterInformation)>,
    mic: Option<Microphone>,
    inputs: Vec<(String, IMMDevice)>,
    refresh: Instant,
    _com: Com,
}
/// Windows only fills the meter of an input device while somebody records from it,
/// so the monitor keeps its own capture stream open. The audio itself is never read.
struct Microphone {
    id: Vec<u16>,
    client: IAudioClient,
    meter: IAudioMeterInformation,
}
impl Microphone {
    unsafe fn id(device: &IMMDevice) -> windows::core::Result<Vec<u16>> {
        let id = device.GetId()?;
        let text = id.as_wide().to_vec();
        CoTaskMemFree(Some(id.0 as _));
        Ok(text)
    }
    unsafe fn open(device: &IMMDevice) -> windows::core::Result<Self> {
        let meter = device.Activate(CLSCTX_ALL, None)?;
        let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
        let format = client.GetMixFormat()?;
        let ready = client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 2_000_000, 0, format, None);
        CoTaskMemFree(Some(format as _));
        ready?;
        client.Start()?;
        Ok(Self { id: Self::id(device)?, client, meter })
    }
}
impl Drop for Microphone {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}
struct Com;
impl Drop for Com {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
unsafe fn device_name(device: &IMMDevice) -> Option<String> {
    let store = device.OpenPropertyStore(STGM_READ).ok()?;
    let name = store.GetValue(&PKEY_Device_FriendlyName).ok()?.to_string();
    (!name.is_empty()).then_some(name)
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
                inputs: Vec::new(),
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
    unsafe fn refresh_microphone(&mut self, cfg: &Settings) {
        self.inputs.clear();
        if !cfg.microphone {
            self.mic = None;
            return;
        }
        if let Ok(list) = self.devices.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE) {
            for i in 0..list.GetCount().unwrap_or_default() {
                if let Ok(device) = list.Item(i) {
                    if let Some(name) = device_name(&device) {
                        self.inputs.push((name, device));
                    }
                }
            }
        }
        // An unplugged device falls back to the default one.
        let device = self
            .inputs
            .iter()
            .find(|(name, _)| *name == cfg.microphone_name)
            .map(|(_, device)| device.clone())
            .or_else(|| self.devices.GetDefaultAudioEndpoint(eCapture, eCommunications).ok());
        let Some(device) = device else {
            self.mic = None;
            return;
        };
        let same = self
            .mic
            .as_ref()
            .is_some_and(|mic| Microphone::id(&device).is_ok_and(|id| id == mic.id));
        if !same {
            self.mic = None;
            self.mic = Microphone::open(&device).ok();
        }
    }
    pub fn sample(&mut self, cfg: &Settings, out: &mut Status) -> bool {
        unsafe {
            if Instant::now() >= self.refresh || cfg.microphone != self.mic.is_some() && !cfg.microphone {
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
                self.refresh_microphone(cfg);
            }
            for (name, meter) in &self.meters {
                out.applications
                    .push((name.clone(), meter.GetPeakValue().unwrap_or(0.)));
            }
            out.microphones = self.inputs.iter().map(|(name, _)| name.clone()).collect();
            if cfg.microphone {
                match self.mic.as_ref().map(|m| m.meter.GetPeakValue()) {
                    Some(Ok(peak)) => out.microphone = peak,
                    _ => {
                        self.mic = None;
                        out.error = Some(
                            "Микрофон недоступен. Проверь доступ в параметрах Windows: Конфиденциальность → Микрофон".into(),
                        );
                    }
                }
            }
        }
        true
    }
}

/// `cargo test live_levels -- --ignored --nocapture` prints what the monitor hears.
#[test]
#[ignore = "нужны настоящие звуковые устройства"]
fn live_levels() {
    let cfg = Settings { enabled: true, any_app: true, microphone: true, ..Default::default() };
    let mut backend = Backend::new().unwrap();
    let mut best = Status::default();
    for _ in 0..60 {
        let mut now = Status::default();
        assert!(backend.sample(&cfg, &mut now));
        now.collect(&cfg);
        for (name, peak) in now.applications {
            match best.applications.iter_mut().find(|(known, _)| *known == name) {
                Some((_, old)) => *old = old.max(peak),
                None => best.applications.push((name, peak)),
            }
        }
        best.microphone = best.microphone.max(now.microphone);
        best.error = now.error;
        std::thread::sleep(Duration::from_millis(50));
    }
    for (name, peak) in &best.applications {
        println!("{name}: {:.0} дБ", decibels(*peak));
    }
    println!("микрофон: {:.0} дБ, ошибка: {:?}", decibels(best.microphone), best.error);
    let mut now = Status::default();
    backend.sample(&cfg, &mut now);
    for name in now.microphones {
        let cfg = Settings { microphone_name: name.clone(), ..cfg.clone() };
        backend.refresh = Instant::now();
        let mut peak = 0f32;
        for _ in 0..12 {
            let mut now = Status::default();
            backend.sample(&cfg, &mut now);
            peak = peak.max(now.microphone);
            std::thread::sleep(Duration::from_millis(30));
        }
        println!("вход {name}: {:.0} дБ", decibels(peak));
    }
}

use crate::{
    network::{self, CheckedRequest},
    ui::Tone,
    App,
};
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    io::{Cursor, Read},
    sync::{
        atomic::{AtomicU64, Ordering::Relaxed},
        Arc,
    },
    time::{Duration, Instant},
};

const REPO: &str = "https://github.com/aeviww/yandex-music-client/releases";
const API: &str = "https://api.github.com/repos/aeviww/yandex-music-client/releases?per_page=100";
const INTERVAL: Duration = Duration::from_secs(6 * 3600);
const MAX: u64 = 256 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Branch {
    Native,
    V2,
}
impl Branch {
    pub fn name(self) -> &'static str {
        match self {
            Self::Native => "noweb",
            Self::V2 => "v2",
        }
    }
}
fn parse_tag(tag: &str) -> Option<(Branch, Version)> {
    let (branch, raw) = if let Some(v) = tag.strip_prefix("noweb-v") {
        (Branch::Native, v)
    } else if let Some(v) = tag.strip_prefix("v2-v") {
        (Branch::V2, v)
    } else if let Some(v) = tag.strip_prefix(['a', 'b', 'r']) {
        (Branch::V2, v)
    } else {
        return None;
    };
    let ver = Version::parse(raw)
        .or_else(|_| Version::parse(&format!("{raw}.0")))
        .ok()?;
    Some((branch, ver))
}
pub fn installed() -> (Branch, Version) {
    let tag = option_env!("MASHIRO_RELEASE_TAG")
        .unwrap_or("")
        .trim_start_matches("refs/tags/");
    parse_tag(tag).unwrap_or_else(|| {
        (
            Branch::Native,
            Version::parse(env!("CARGO_PKG_VERSION")).unwrap(),
        )
    })
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub notify: bool,
    pub automatic: Option<bool>,
    pub branch: Branch,
    pub dismissed: String,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            notify: true,
            automatic: None,
            branch: installed().0,
            dismissed: String::new(),
        }
    }
}

#[derive(Deserialize, Clone)]
struct Asset {
    name: String,
    digest: Option<String>,
}
#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    body: Option<String>,
    assets: Vec<Asset>,
}
#[derive(Clone)]
pub struct Update {
    pub tag: String,
    pub version: Version,
    pub notes: String,
    asset: Option<Asset>,
}
impl Update {
    pub fn url(&self) -> String {
        format!("{REPO}/tag/{}", self.tag)
    }
    pub fn compatible(&self) -> bool {
        self.asset.is_some()
    }
}
fn platform() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Some("windows-x64"),
        ("macos", "aarch64") => Some("macos-arm64"),
        ("linux", "x86_64") => Some("linux-x64"),
        _ => None,
    }
}
fn select_asset(assets: &[Asset], platform: &str) -> Option<Asset> {
    let formats = match platform {
        "windows-x64" => &["exe", "zip", "tar.gz"][..],
        "macos-arm64" => &["dmg", "tar.gz", "zip"][..],
        "linux-x64" => &["tar.gz", "zip"][..],
        _ => return None,
    };
    formats.iter().find_map(|extension| {
        let name = format!("mashiro-native-{platform}.{extension}");
        assets
            .iter()
            .find(|asset| {
                asset.name == name
                    && asset
                        .digest
                        .as_deref()
                        .and_then(|digest| digest.strip_prefix("sha256:"))
                        .is_some_and(|digest| {
                            digest.len() == 64 && digest.bytes().all(|c| c.is_ascii_hexdigit())
                        })
            })
            .cloned()
    })
}

fn latest(list: Vec<Release>, branch: Branch, current: &Version) -> Option<Update> {
    list.into_iter()
        .filter(|r| !r.draft)
        .filter_map(|r| {
            let (channel, version) = parse_tag(&r.tag_name)?;
            if branch != channel || version.cmp_precedence(current).is_le() {
                return None;
            }
            let asset = platform().and_then(|platform| select_asset(&r.assets, platform));
            Some(Update {
                version,
                tag: r.tag_name,
                notes: r
                    .body
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| "Автор не добавил описание релиза.".into()),
                asset,
            })
        })
        .max_by(|a, b| a.version.cmp_precedence(&b.version))
}
/// Bytes received and expected, for the progress bar.
#[derive(Default)]
pub struct Progress {
    done: AtomicU64,
    total: AtomicU64,
}
impl Progress {
    pub fn share(&self) -> Option<f32> {
        let total = self.total.load(Relaxed);
        (total > 0).then(|| (self.done.load(Relaxed) as f32 / total as f32).min(1.))
    }
}
async fn fetch(url: &str, limit: usize, progress: &Progress) -> Result<Vec<u8>, String> {
    let client = network::builder()
        .user_agent("mashiro-native")
        .timeout(Duration::from_secs(180))
        .build()
        .map_err(|e| e.to_string())?;
    let mut response = client
        .get(url)
        .send_checked("Обновление mashiro")
        .await
        .map_err(|_| "Нет соединения с GitHub")?;
    if !response.status().is_success() {
        return Err(format!("GitHub вернул ошибку {}", response.status()));
    }
    progress.total.store(response.content_length().unwrap_or(0), Relaxed);
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "Загрузка прервана")?
    {
        if bytes.len() + chunk.len() > limit {
            return Err("Файл слишком большой".into());
        }
        bytes.extend_from_slice(&chunk);
        progress.done.store(bytes.len() as u64, Relaxed);
    }
    Ok(bytes)
}
fn unpack(data: &[u8], asset: &Asset, mut output: impl std::io::Write) -> Result<(), String> {
    let digest = format!("sha256:{:x}", Sha256::digest(data));
    if asset.digest.as_deref() != Some(&digest) {
        return Err("Контрольная сумма не совпала".into());
    }
    if asset.name.ends_with(".exe") {
        return copy_executable(data, &mut output);
    }
    #[cfg(target_os = "macos")]
    if asset.name.ends_with(".dmg") {
        return unpack_disk_image(data, &mut output);
    }
    extract(data, asset.name.ends_with(".zip"), true, &mut output)
}

fn copy_executable(input: impl Read, output: &mut dyn std::io::Write) -> Result<(), String> {
    let size = std::io::copy(&mut input.take(MAX + 1), output).map_err(|e| e.to_string())?;
    if size == 0 || size > MAX {
        return Err("Неверный размер программы".into());
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn unpack_disk_image(data: &[u8], output: &mut dyn std::io::Write) -> Result<(), String> {
    use std::process::{Command, Stdio};

    let staging = tempfile::tempdir().map_err(|e| e.to_string())?;
    let image = staging.path().join("mashiro.dmg");
    let mount = staging.path().join("volume");
    std::fs::write(&image, data).map_err(|e| e.to_string())?;
    std::fs::create_dir(&mount).map_err(|e| e.to_string())?;
    let attached = Command::new("/usr/bin/hdiutil")
        .args([
            "attach",
            "-readonly",
            "-nobrowse",
            "-noautoopen",
            "-mountpoint",
        ])
        .arg(&mount)
        .arg(&image)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if !attached.status.success() {
        return Err("Не удалось открыть образ обновления".into());
    }

    let result = std::fs::File::open(mount.join("mashiro.app/Contents/MacOS/mashiro"))
        .map_err(|_| "В образе нет приложения mashiro".to_string())
        .and_then(|file| copy_executable(file, output));
    let detached = Command::new("/usr/bin/hdiutil")
        .arg("detach")
        .arg(&mount)
        .output();
    if !detached.is_ok_and(|result| result.status.success()) {
        // Avoid recursively cleaning up a mounted volume.
        let _ = staging.keep();
        return Err("Не удалось отключить образ обновления".into());
    }
    result
}

// GitHub Actions artifacts may wrap the platform archive in a second ZIP.
// Only read the expected file and allow at most one wrapper.
fn extract(
    data: &[u8],
    zip_format: bool,
    wrapped: bool,
    output: &mut dyn std::io::Write,
) -> Result<(), String> {
    let exe = if cfg!(windows) {
        "mashiro.exe"
    } else {
        "mashiro"
    };
    let valid =
        |name: &str| name == exe || name == format!("./{exe}") || name == format!("package/{exe}");
    if zip_format {
        let mut archive = zip::ZipArchive::new(Cursor::new(data)).map_err(|e| e.to_string())?;
        for i in 0..archive.len() {
            let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
            if file.is_file() && valid(file.name()) {
                return copy_executable(&mut file, output);
            }
            if wrapped && file.is_file() {
                let base = format!(
                    "mashiro-native-{}",
                    platform().ok_or("Неизвестная платформа")?
                );
                let inner_zip = file.name() == format!("{base}.zip");
                if inner_zip || file.name() == format!("{base}.tar.gz") {
                    let mut inner = Vec::new();
                    file.take(MAX + 1)
                        .read_to_end(&mut inner)
                        .map_err(|e| e.to_string())?;
                    if inner.len() as u64 > MAX {
                        return Err("Слишком большой архив".into());
                    }
                    return extract(&inner, inner_zip, false, output);
                }
            }
        }
    } else {
        let mut archive =
            tar::Archive::new(flate2::read::GzDecoder::new(data).take(MAX + 1024 * 1024));
        for file in archive.entries().map_err(|e| e.to_string())? {
            let mut file = file.map_err(|e| e.to_string())?;
            if file.header().entry_type().is_file()
                && valid(&String::from_utf8_lossy(&file.path_bytes()))
            {
                return copy_executable(&mut file, output);
            }
        }
    }
    Err("В архиве нет приложения mashiro".into())
}
async fn install(update: Update, progress: Arc<Progress>) -> Result<(), String> {
    let asset = update.asset.ok_or("Нет подходящей сборки")?;
    let url = format!("{REPO}/download/{}/{}", update.tag, asset.name);
    let data = fetch(&url, MAX as usize, &progress).await?;
    tokio::task::spawn_blocking(move || replace_binary(&data, &asset))
        .await
        .map_err(|e| e.to_string())?
}

fn replace_binary(data: &[u8], asset: &Asset) -> Result<(), String> {
    let mut file = tempfile::NamedTempFile::new().map_err(|e| e.to_string())?;
    unpack(data, asset, &mut file)?;
    use std::io::Seek;
    file.rewind().map_err(|e| e.to_string())?;
    let mut header = [0; 4];
    file.read_exact(&mut header).map_err(|e| e.to_string())?;
    let valid = match std::env::consts::OS {
        "linux" => header == *b"\x7fELF",
        "windows" => header.starts_with(b"MZ"),
        "macos" => matches!(
            header,
            [0xcf, 0xfa, 0xed, 0xfe] | [0xca, 0xfe, 0xba, 0xbe] | [0xca, 0xfe, 0xba, 0xbf]
        ),
        _ => false,
    };
    if !valid {
        return Err("Неверный формат приложения".into());
    }
    let path = file.into_temp_path();
    self_replace::self_replace(&path).map_err(|e| format!("Не удалось заменить приложение. {e}"))
}
#[derive(Default)]
pub struct State {
    pub release: Option<Update>,
    pub show: bool,
    pub busy: bool,
    pub ready: bool,
    pub failed: bool,
    pub installing: bool,
    pub progress: Arc<Progress>,
    pub message: String,
    pub checked: Option<Instant>,
}
impl App {
    pub(crate) fn check_updates(&mut self, manual: bool) {
        if self.updates.busy || self.updates.ready {
            return;
        }
        if !manual && !self.prefs.updates.notify && self.prefs.updates.automatic != Some(true) {
            return;
        }
        if !manual && self.updates.checked.is_some_and(|t| t.elapsed() < INTERVAL) {
            return;
        }
        let branch = self.prefs.updates.branch;
        self.updates.busy = true;
        self.updates.checked = Some(Instant::now());
        self.ctx.request_repaint_after(INTERVAL);
        self.updates.failed = false;
        self.updates.message = "Проверяем обновления…".into();
        self.task(
            async move {
                let data = fetch(API, 8 * 1024 * 1024, &Progress::default()).await?;
                let list = serde_json::from_slice(&data)
                    .map_err(|_| "Не удалось прочитать список релизов")?;
                Ok(latest(list, branch, &installed().1))
            },
            move |app, result| {
                app.updates.busy = false;
                if branch != app.prefs.updates.branch {
                    app.updates = State::default();
                    return;
                }
                match result {
                    Err(e) => {
                        app.updates.failed = true;
                        app.updates.message = e;
                    }
                    Ok(None) => {
                        app.updates.message = "Установлена последняя версия".into();
                        app.updates.release = None;
                        app.updates.show = false;
                    }
                    Ok(Some(release)) => {
                        let auto =
                            app.prefs.updates.automatic == Some(true) && release.compatible();
                        let news = !manual && !auto && app.prefs.updates.notify && app.prefs.updates.dismissed != release.tag;
                        if news {
                            app.notify_with(
                                Tone::Info,
                                format!("Вышла версия {}", release.version),
                                "Посмотри, что изменилось.",
                                Some(("Что нового", Box::new(|app| app.updates.show = true))),
                            );
                        }
                        app.updates.message = format!("Доступна версия {}", release.version);
                        app.updates.release = Some(release);
                        if auto {
                            app.install_update()
                        }
                    }
                }
            },
        );
    }
    /// Starts the installed version and closes this one.
    pub(crate) fn restart(&mut self) {
        self.capture_playback_session();
        // The new copy reads the settings at once.
        if let Err(error) = self.try_save_prefs() {
            eprintln!("Не удалось сохранить настройки: {error}");
        }
        let started = std::env::current_exe().and_then(|exe| std::process::Command::new(exe).spawn());
        match started {
            Ok(_) => self.ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Close),
            Err(e) => self.notify(Tone::Bad, "Не удалось перезапустить", e.to_string()),
        }
    }
    pub(crate) fn install_update(&mut self) {
        if self.updates.busy || self.updates.ready {
            return;
        }
        let Some(release) = self.updates.release.clone() else {
            return;
        };
        self.updates.busy = true;
        self.updates.installing = true;
        self.updates.failed = false;
        self.updates.progress = Default::default();
        let progress = self.updates.progress.clone();
        self.updates.message = "Скачиваем и проверяем обновление…".into();
        self.task(install(release, progress), |app, result| {
            app.updates.busy = false;
            app.updates.installing = false;
            match result {
                Ok(()) => {
                    app.updates.ready = true;
                    app.updates.message = "Новая версия включится после перезапуска".into();
                    if app.prefs.updates.notify && !app.updates.show {
                        app.notify_with(
                            Tone::Good,
                            "Обновление установлено",
                            "Новая версия включится после перезапуска.",
                            Some(("Перезапустить", Box::new(|app| app.restart()))),
                        );
                    }
                }
                Err(e) => {
                    app.updates.failed = true;
                    app.updates.message = e;
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn release(tag: &str) -> Release {
        Release {
            tag_name: tag.into(),
            draft: false,
            body: Some("Что нового".into()),
            assets: vec![],
        }
    }
    #[test]
    fn channels_and_version_order() {
        let mut draft = release("noweb-v9.0.0");
        draft.draft = true;
        let update = latest(
            vec![
                draft,
                release("noweb-v0.10.0"),
                release("b1.2"),
                release("noweb-v0.9.0"),
            ],
            Branch::Native,
            &Version::new(0, 2, 0),
        )
        .unwrap();
        assert_eq!(update.tag, "noweb-v0.10.0");
        assert_eq!(update.notes, "Что нового");
        assert!(!update.compatible());
        assert_eq!(parse_tag("b1.2"), Some((Branch::V2, Version::new(1, 2, 0))));
        assert!(latest(
            vec![release("noweb-v0.2.0")],
            Branch::Native,
            &Version::new(0, 2, 0)
        )
        .is_none());
    }
    #[test]
    fn old_preferences_prompt_once() {
        let prefs: crate::Prefs = serde_json::from_str("{}").unwrap();
        assert_eq!(prefs.updates.automatic, None);
        assert_eq!(prefs.updates.branch, installed().0);
        let saved: Preferences =
            serde_json::from_str(r#"{"automatic":false,"branch":"V2"}"#).unwrap();
        assert!(saved.notify);
        assert_eq!(saved.automatic, Some(false));
        assert_eq!(saved.branch, Branch::V2);
    }
    fn checked_asset(name: &str, data: &[u8]) -> Asset {
        Asset {
            name: name.into(),
            digest: Some(format!("sha256:{:x}", Sha256::digest(data))),
        }
    }

    #[test]
    fn prefers_direct_platform_downloads_and_keeps_archive_fallback() {
        for (platform, direct, legacy) in [
            ("windows-x64", "exe", "zip"),
            ("macos-arm64", "dmg", "tar.gz"),
        ] {
            let direct = format!("mashiro-native-{platform}.{direct}");
            let legacy = format!("mashiro-native-{platform}.{legacy}");
            let mut assets = [
                checked_asset(&legacy, b"old"),
                checked_asset(&direct, b"new"),
            ];
            assert_eq!(select_asset(&assets, platform).unwrap().name, direct);
            assets[1].digest = None;
            assert_eq!(select_asset(&assets, platform).unwrap().name, legacy);
        }
    }

    #[test]
    fn copies_executable_only_after_verifying_checksum() {
        let data = b"MZ test executable";
        let asset = checked_asset("mashiro-native-windows-x64.exe", data);
        let mut out = Vec::new();
        assert!(unpack(b"MZ invalid", &asset, &mut out).is_err());
        assert!(out.is_empty());
        unpack(data, &asset, &mut out).unwrap();
        assert_eq!(out, data);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn unpacks_application_from_disk_image() {
        let dir = tempfile::tempdir().unwrap();
        let package = dir.path().join("package");
        let binary = package.join("mashiro.app/Contents/MacOS/mashiro");
        std::fs::create_dir_all(binary.parent().unwrap()).unwrap();
        std::fs::write(binary, b"test executable").unwrap();
        let image = dir.path().join("mashiro.dmg");
        assert!(std::process::Command::new("/usr/bin/hdiutil")
            .args(["create", "-quiet", "-format", "UDZO", "-srcfolder"])
            .arg(package)
            .arg(&image)
            .status()
            .unwrap()
            .success());
        let data = std::fs::read(image).unwrap();
        let asset = checked_asset("mashiro-native-macos-arm64.dmg", &data);
        let mut out = Vec::new();
        unpack(&data, &asset, &mut out).unwrap();
        assert_eq!(out, b"test executable");
    }

    #[test]
    fn nested_zip_and_checksum() {
        use std::io::Write;
        fn archive(name: &str, data: &[u8]) -> Vec<u8> {
            let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(data).unwrap();
            zip.finish().unwrap().into_inner()
        }
        let Some(platform) = platform() else { return };
        let name = format!("mashiro-native-{platform}.zip");
        let inner = archive(
            if cfg!(windows) {
                "mashiro.exe"
            } else {
                "mashiro"
            },
            b"example",
        );
        let bytes = archive(&name, &inner);
        let asset = Asset {
            name,
            digest: Some(format!("sha256:{:x}", Sha256::digest(&bytes))),
        };
        let mut out = Vec::new();
        assert!(unpack(&inner, &asset, &mut out).is_err());
        assert!(out.is_empty());
        unpack(&bytes, &asset, &mut out).unwrap();
        assert_eq!(out, b"example");
    }
    #[test]
    #[ignore = "requires a downloaded GitHub release JSON and native archive"]
    fn published_release() {
        let releases = std::fs::read(std::env::var("MASHIRO_TEST_RELEASES").unwrap()).unwrap();
        let bytes = std::fs::read(std::env::var("MASHIRO_TEST_ARCHIVE").unwrap()).unwrap();
        let release = latest(
            serde_json::from_slice(&releases).unwrap(),
            Branch::Native,
            &Version::new(0, 1, 0),
        )
        .unwrap();
        let mut out = Vec::new();
        unpack(&bytes, release.asset.as_ref().unwrap(), &mut out).unwrap();
        assert!(out.len() > 1024);
    }
}

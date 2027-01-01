pub fn valid(id: &str) -> bool {
    (1..=40).contains(&id.len())
        && id
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

pub fn argument() -> Option<String> {
    let arg = std::env::args_os().nth(1)?.into_string().ok()?;
    let id = arg.strip_prefix("mashiro://theme/")?;
    valid(id).then(|| id.to_owned())
}

pub async fn forward() -> bool {
    let Some(id) = argument() else { return false };
    let Ok(client) = crate::network::builder()
        .no_proxy()
        .timeout(std::time::Duration::from_secs(2))
        .build()
    else {
        return false;
    };
    client
        .post("http://127.0.0.1:39761/theme")
        .header("Origin", crate::web_login::ORIGIN)
        .body(id)
        .send()
        .await
        .is_ok_and(|r| r.status().as_u16() == 202)
}

#[cfg(windows)]
pub fn register() -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    let exe = std::env::current_exe()?;
    let reg = std::env::var_os("SystemRoot")
        .map(std::path::PathBuf::from)
        .ok_or(std::io::ErrorKind::NotFound)?
        .join("System32/reg.exe");
    let key = r"HKCU\Software\Classes\mashiro";
    for (path, args) in [
        (key.to_owned(), vec!["/ve", "/d", "URL:mashiro"]),
        (key.to_owned(), vec!["/v", "URL Protocol", "/d", ""]),
        (
            format!(r"{}\shell\open\command", key),
            vec!["/ve", "/d", &format!(r#""{}" "%1""#, exe.display())],
        ),
    ] {
        if !std::process::Command::new(&reg)
            .creation_flags(0x08000000)
            .args(["add", &path])
            .args(args)
            .arg("/f")
            .output()?
            .status
            .success()
        {
            return Err(std::io::Error::other("mashiro URL registration failed"));
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn register() -> std::io::Result<()> {
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".local/share"))
        })
        .ok_or(std::io::ErrorKind::NotFound)?;
    let dir = data.join("applications");
    std::fs::create_dir_all(&dir)?;
    let exe = std::env::current_exe()?;
    let path = exe.to_string_lossy();
    if path.contains(['\n', '\r', '"', '%', '\\', '`', '$']) {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    std::fs::write(dir.join("mashiro-theme.desktop"), format!("[Desktop Entry]\nType=Application\nName=mashiro\nNoDisplay=true\nExec=\"{path}\" %u\nMimeType=x-scheme-handler/mashiro;\n"))?;
    if !std::process::Command::new("xdg-mime")
        .args([
            "default",
            "mashiro-theme.desktop",
            "x-scheme-handler/mashiro",
        ])
        .status()?
        .success()
    {
        return Err(std::io::Error::other("mashiro URL registration failed"));
    }
    Ok(())
}

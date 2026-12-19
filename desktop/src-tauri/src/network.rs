use reqwest::{Client, RequestBuilder, Response, Url};
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicU32, Ordering},
        Mutex, OnceLock,
    },
    time::Duration,
};
use tauri::{AppHandle, Emitter};
use tokio::sync::oneshot;

#[derive(Default, serde::Deserialize)]
pub struct Policy {
    mode: String,
    servers: Vec<String>,
    allowed: Vec<String>,
    #[serde(default)]
    blocked: Vec<String>,
    together: bool,
    share: bool,
}
// Range requests for the same playback share the user's one-time decision.
static PLAYING: Mutex<Option<Url>> = Mutex::new(None);
#[tauri::command]
pub async fn select_audio(target: Option<String>) -> Result<(), String> {
    *PLAYING.lock().unwrap() = None;
    if let Some(raw) = target {
        let url = Url::parse(&raw).map_err(|e| e.to_string())?;
        network_access(raw, "Загрузка другой версии трека".into()).await?;
        *PLAYING.lock().unwrap() = Some(url);
    }
    Ok(())
}
static APP: OnceLock<AppHandle> = OnceLock::new();
static POLICY: std::sync::LazyLock<Mutex<Policy>> = std::sync::LazyLock::new(Default::default);
static WAITING: std::sync::LazyLock<Mutex<HashMap<u32, (String, oneshot::Sender<bool>)>>> =
    std::sync::LazyLock::new(Default::default);
static NEXT: AtomicU32 = AtomicU32::new(1);
pub fn init(app: &AppHandle) {
    let _ = APP.set(app.clone());
}
pub fn builder() -> reqwest::ClientBuilder {
    Client::builder().redirect(reqwest::redirect::Policy::none())
}

#[tauri::command]
pub fn configure_network(policy: Policy) {
    let mut current = POLICY.lock().unwrap();
    *PLAYING.lock().unwrap() = None;
    *current = policy;
    WAITING.lock().unwrap().clear();
}
pub fn enabled(together: bool) -> Result<(), String> {
    let p = POLICY.lock().unwrap();
    let active = if together { p.together } else { p.share };
    if active {
        Ok(())
    } else {
        Err("Функция отключена в настройках сети".into())
    }
}
#[tauri::command]
pub fn network_reply(ids: Vec<u32>, allow: bool, remember: bool) {
    let mut policy = POLICY.lock().unwrap();
    let mut waiting = WAITING.lock().unwrap();
    for id in ids {
        if let Some((host, tx)) = waiting.remove(&id) {
            if remember {
                let list = if allow { &mut policy.allowed } else { &mut policy.blocked };
                if !list.contains(&host) {
                    list.push(host);
                }
            }
            let _ = tx.send(allow);
        }
    }
}
fn yandex(host: &str) -> bool {
    [
        "yandex.ru",
        "yandex.net",
        "yandex.com",
        "yastatic.net",
        "yandexmusic.net",
        "yandexmusic.ru",
        "yandex.st",
        "ya.ru",
    ]
    .iter()
    .any(|base| host == *base || host.strip_suffix(base).is_some_and(|s| s.ends_with('.')))
}
impl Policy {
    fn blocked(&self, host: &str) -> bool {
        let normalized = host.trim_end_matches('.').to_ascii_lowercase();
        let host = normalized.as_str();
        self.blocked.iter().any(|base| {
            host == base || host.strip_suffix(base.as_str()).is_some_and(|s| s.ends_with('.'))
        })
    }
    fn decision(&self, host: &str) -> Option<bool> {
        if self.blocked(host) {
            return Some(false);
        }
        if yandex(host) || self.servers.iter().any(|h| h == host) || self.mode == "open" {
            return Some(true);
        }
        if self.mode != "ask" {
            return Some(false);
        }
        self.allowed.iter().any(|h| h == host).then_some(true)
    }
}
#[tauri::command]
pub async fn network_access(url: String, reason: String) -> Result<(), String> {
    let url = Url::parse(&url).map_err(|e| e.to_string())?;
    let host = url
        .host_str()
        .ok_or("Нет адреса сервера")?
        .to_ascii_lowercase();
    let denied = format!("Подключение к {host} запрещено");
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = oneshot::channel();
    {
        let p = POLICY.lock().unwrap();
        if let Some(allow) = p.decision(&host) {
            return if allow { Ok(()) } else { Err(denied) };
        }
        WAITING.lock().unwrap().insert(id, (host.clone(), tx));
    }
    let sent = APP.get().is_some_and(|app| {
        app.emit(
            "network-request",
            serde_json::json!({"id":id,"host":host,"reason":reason}),
        )
        .is_ok()
    });
    let ok = sent
        && matches!(
            tokio::time::timeout(Duration::from_secs(180), rx).await,
            Ok(Ok(true))
        );
    if WAITING.lock().unwrap().remove(&id).is_some() {
        if let Some(app) = APP.get() {
            let _ = app.emit("network-expired", id);
        }
    }
    if ok {
        Ok(())
    } else {
        Err(denied)
    }
}

pub(crate) trait CheckedRequest {
    async fn send_checked(self, reason: &str) -> Result<Response, String>;
}
impl CheckedRequest for RequestBuilder {
    async fn send_checked(self, reason: &str) -> Result<Response, String> {
        let (client, request) = self.build_split();
        let mut request = request.map_err(|e| e.to_string())?;
        let mut approved = None;
        for _ in 0..=10 {
            let url = request.url().clone();
            if approved.as_deref() != url.host_str()
                && !(reason == "Загрузка аудио" && PLAYING.lock().unwrap().as_ref() == Some(&url))
            {
                network_access(url.to_string(), reason.into()).await?;
                approved = url.host_str().map(str::to_owned);
            }
            let method = request.method().clone();
            let range = request.headers().get("range").cloned();
            let response = client.execute(request).await.map_err(|e| e.to_string())?;
            if !matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
                return Ok(response);
            }
            if method != reqwest::Method::GET && method != reqwest::Method::HEAD {
                return Err("Перенаправление при отправке данных запрещено".into());
            }
            let location = response
                .headers()
                .get("location")
                .and_then(|v| v.to_str().ok())
                .ok_or("Нет адреса перенаправления")?;
            let next = url.join(location).map_err(|e| e.to_string())?;
            let mut redirected = client.request(method, next);
            if let Some(value) = range {
                redirected = redirected.header("range", value)
            }
            request = redirected.build().map_err(|e| e.to_string())?;
        }
        Err("Слишком много перенаправлений".into())
    }
}

#[tauri::command]
pub async fn check_server(url: String, relay: bool) -> Result<(), String> {
    let url = Url::parse(&url).map_err(|e| e.to_string())?;
    if let Some(host) = url.host_str() {
        let p = POLICY.lock().unwrap();
        if p.blocked(host) {
            return Err("Домен заблокирован".into());
        }
    }
    if relay {
        let (socket, _) = tokio::time::timeout(
            Duration::from_secs(7),
            tokio_tungstenite::connect_async(url.as_str()),
        )
        .await
        .map_err(|_| "Сервер не ответил")?
        .map_err(|e| e.to_string())?;
        drop(socket);
    } else {
        let res = builder()
            .timeout(Duration::from_secs(7))
            .build()
            .map_err(|e| e.to_string())?
            .get(url)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if res.status().is_server_error() {
            return Err(res.status().to_string());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn isolation_checks_redirects_before_contacting_another_host() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let local = listener.local_addr().unwrap();
        configure_network(Policy {
            mode: "isolate".into(),
            servers: vec!["127.0.0.1".into()],
            ..Default::default()
        });
        let task = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0u8; 1024];
            stream.read(&mut buffer).unwrap();
            stream.write_all(b"HTTP/1.1 302 Found\r\nLocation: https://other.invalid/track\r\nContent-Length: 0\r\n\r\n").unwrap();
        });
        let result = builder()
            .no_proxy()
            .build()
            .unwrap()
            .get(format!("http://{local}/"))
            .send_checked("test")
            .await;
        task.join().unwrap();
        configure_network(Policy::default());
        assert_eq!(result.unwrap_err(), "Подключение к other.invalid запрещено");
    }

    #[test]
    fn blocked_domains_override_server_and_mode() {
        let mut p = Policy {
            blocked: vec!["example.org".into()],
            servers: vec!["example.org".into()],
            allowed: vec!["api.example.org".into()],
            ..Default::default()
        };
        for mode in ["isolate", "open", "ask"] {
            p.mode = mode.into();
            for host in ["example.org", "api.EXAMPLE.org.", "a.b.example.org"] {
                assert_eq!(p.decision(host), Some(false));
            }
            assert!(!p.blocked("notexample.org"));
        }
    }

    #[test]
    fn modes() {
        let mut p = Policy {
            mode: "isolate".into(),
            servers: vec!["relay.example".into()],
            allowed: vec!["lrclib.net".into()],
            ..Default::default()
        };
        assert_eq!(p.decision("api.music.yandex.net"), Some(true));
        assert_eq!(p.decision("relay.example"), Some(true));
        for host in ["lrclib.net", "notyandex.net", "yandex.ru.example.org"] {
            assert_eq!(p.decision(host), Some(false));
        }
        p.mode = "ask".into();
        assert_eq!(p.decision("lrclib.net"), Some(true));
        assert_eq!(p.decision("api.lrclib.net"), None);
        p.mode = "open".into();
        assert_eq!(p.decision("api.lrclib.net"), Some(true));
    }
}

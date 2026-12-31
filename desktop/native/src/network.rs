use reqwest::{Client, RequestBuilder, Response, Url};
pub fn builder() -> reqwest::ClientBuilder {
    Client::builder().redirect(reqwest::redirect::Policy::none())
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
pub(crate) async fn network_access(url: String, reason: String) -> Result<(), String> {
    let u = Url::parse(&url).map_err(|e| e.to_string())?;
    if reason == "Обновление mashiro" {
        let trusted = match u.host_str() {
            Some("api.github.com") => u.path() == "/repos/aeviww/yandex-music-client/releases",
            Some("github.com") => u.path().starts_with("/aeviww/yandex-music-client/releases/download/"),
            Some("release-assets.githubusercontent.com" | "objects.githubusercontent.com") => true,
            _ => false,
        };
        return if trusted && u.scheme() == "https" && u.port_or_known_default() == Some(443)
            && u.username().is_empty() && u.password().is_none() {
            Ok(())
        } else {
            Err("Недопустимый адрес обновления".into())
        };
    }
    if reason == "статистика запусков" {
        if u.scheme() == "https"
            && u.host_str() == Some("analytics.aevi.lol")
            && u.port_or_known_default() == Some(443)
            && u.username().is_empty()
            && u.password().is_none()
            && u.query().is_none()
            && u.fragment().is_none()
            && u.path() == "/events"
        {
            return Ok(());
        }
        return Err("Недопустимый адрес статистики".into());
    }
    if reason == "Проверка AI-треков" {
        let artist_path = u.path().strip_prefix("/api/artist/").is_some_and(|id| {
            !id.is_empty() && id.len() <= 20 && id.bytes().all(|b| b.is_ascii_digit())
        });
        if u.scheme() == "https"
            && u.host_str() == Some("slopless.art")
            && u.port_or_known_default() == Some(443)
            && u.username().is_empty()
            && u.password().is_none()
            && u.query().is_none()
            && artist_path
        {
            return Ok(());
        }
        return Err("Недопустимый адрес Slopless".into());
    }
    let lyrics = reason == "Поиск текста песни"
        && matches!(u.host_str(), Some("genius.com" | "music.163.com"));
    let extra = match reason.as_str() {
        "Тексты и сведения об исполнителях" => matches!(
            u.host_str(),
            Some("lrclib.net" | "music.163.com" | "api.lyrics.ovh")
        ),
        "Каталог FckCensor" => {
            u.host_str() == Some("raw.githubusercontent.com")
                && u.path().starts_with("/Hazzz895/FckCensorData/")
        }
        "Аудио FckCensor" => {
            matches!(
                u.host_str(),
                Some(
                    "raw.githubusercontent.com"
                        | "media.githubusercontent.com"
                        | "objects.githubusercontent.com"
                        | "release-assets.githubusercontent.com"
                        | "github.com"
                        | "files.catbox.moe"
                        | "cdn.discordapp.com"
                        | "archive.org"
                )
            ) || u.host_str().is_some_and(|h| h.ends_with(".archive.org"))
        }
        "Перевод текста песни" => {
            u.host_str() == Some("translate.googleapis.com")
        }
        _ => false,
    };
    if u.scheme() == "https"
        && u.port_or_known_default() == Some(443)
        && u.username().is_empty()
        && u.password().is_none()
        && (extra || lyrics || u.host_str().is_some_and(yandex))
    {
        Ok(())
    } else {
        Err("Недопустимый адрес сервера".into())
    }
}
#[cfg(test)]
tokio::task_local! {
    pub(crate) static ROUTE_FIXTURE: fn(&reqwest::Request) -> Response;
}

pub(crate) trait CheckedRequest {
    async fn send_checked(self, reason: &str) -> Result<Response, String>;
}
impl CheckedRequest for RequestBuilder {
    async fn send_checked(self, reason: &str) -> Result<Response, String> {
        let (client, request) = self.build_split();
        let mut request = request.map_err(|e| e.without_url().to_string())?;
        for _ in 0..=10 {
            let url = request.url().clone();
            network_access(url.to_string(), reason.into()).await?;
            protect_oauth(&mut request);
            #[cfg(test)]
            if let Ok(response) = ROUTE_FIXTURE.try_with(|fixture| fixture(&request)) {
                return Ok(response);
            }
            let method = request.method().clone();
            let range = request.headers().get("range").cloned();
            let response = client.execute(request).await.map_err(|e| e.without_url().to_string())?;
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

// An API response can point to a separate media server. It must not receive the account token.
fn protect_oauth(request: &mut reqwest::Request) {
    let url = request.url();
    let official_endpoint = match url.host_str() {
        Some("api.music.yandex.net") => true,
        Some("login.yandex.ru") => request.method() == reqwest::Method::GET
            && url.path() == "/info" && url.query() == Some("format=json"),
        _ => false,
    };
    let official = url.scheme() == "https"
        && official_endpoint
        && url.port_or_known_default() == Some(443)
        && url.username().is_empty()
        && url.password().is_none();
    if !official && request.headers().get("authorization")
        .is_some_and(|h| h.as_bytes().starts_with(b"OAuth ")) {
        request.headers_mut().remove("authorization");
    }
}

#[test]
fn yandex_oauth_never_follows_a_media_url() {
    for (url, trusted) in [
        ("https://api.music.yandex.net/account/status", true),
        ("https://login.yandex.ru/info?format=json", true),
        ("https://login.yandex.ru/anything?format=json", false),
        ("https://login.yandex.ru/info?format=json&extra=1", false),
        ("https://example.yandex.net/", false),
        ("https://api.music.yandex.net:444/", false),
        ("https://api.music.yandex.net.example.org/", false),
    ] {
        let mut req = Client::new().get(url).header("Authorization","OAuth fixture").build().unwrap();
        protect_oauth(&mut req);
        assert_eq!(req.headers().contains_key("authorization"), trusted);
    }
}

/// Limit both declared and streamed bytes, including chunked responses.
pub(crate) async fn bounded_text(mut response: Response, max: usize) -> Result<String, String> {
    if !response.status().is_success() {
        return Err(format!("Сервер ответил {}", response.status().as_u16()));
    }
    let too_large = "Ответ сервера слишком большой";
    if response.content_length().is_some_and(|size| size > max as u64) {
        return Err(too_large.into());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "Ошибка чтения ответа")? {
        if chunk.len() > max - bytes.len() {
            return Err(too_large.into());
        }
        bytes.extend_from_slice(&chunk);
    }
    String::from_utf8(bytes).map_err(|_| "Некорректный текст ответа".into())
}

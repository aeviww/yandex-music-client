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
    if u.scheme() == "https" && (extra || lyrics || u.host_str().is_some_and(yandex)) {
        Ok(())
    } else {
        Err("Недопустимый адрес сервера".into())
    }
}
pub(crate) trait CheckedRequest {
    async fn send_checked(self, reason: &str) -> Result<Response, String>;
}
impl CheckedRequest for RequestBuilder {
    async fn send_checked(self, reason: &str) -> Result<Response, String> {
        let (client, request) = self.build_split();
        let mut request = request.map_err(|e| e.to_string())?;
        for _ in 0..=10 {
            let url = request.url().clone();
            network_access(url.to_string(), reason.into()).await?;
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

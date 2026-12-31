use super::*;

fn avatar(account: &YAccount) -> Option<String> {
    if account.is_avatar_empty {
        return None;
    }
    if let Some(raw) = account.avatar_url.as_deref().map(str::trim).filter(|url| !url.is_empty()) {
        let size = if raw.contains("/get-yapic/") { "islands-200" } else { "200x200" };
        let url = raw.trim_start_matches("//").replace("%%", size);
        let url = if url.contains("://") { url } else { format!("https://{url}") };
        if let Ok(url) = reqwest::Url::parse(&url) {
            if matches!(url.scheme(), "http" | "https") && url.has_host()
                && url.username().is_empty() && url.password().is_none()
            {
                return Some(url.into());
            }
        }
    }
    [&account.avatar_id, &account.default_avatar_id]
        .into_iter()
        .flatten()
        .map(val_to_id)
        .find(|id| id.len() <= 160 && id.split('/').all(|segment| {
            !segment.is_empty() && segment.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
        }))
        .map(|id| format!("https://avatars.yandex.net/get-yapic/{id}/islands-200"))
}

impl Yandex {
    pub async fn account_status(&self) -> Result<(ProfileDto, i64), String> {
        let result = self.get_result("/account/status").await?;
        let status: YAccountStatus = serde_json::from_value(result).map_err(|e| e.to_string())?;
        let uid = status.account.uid.unwrap_or_default();
        let avatar_url = avatar(&status.account);
        let profile = ProfileDto {
            uid: status.account.uid,
            login: status.account.login.clone(),
            display_name: status.account.display_name.or(status.account.full_name),
            avatar_url,
            has_plus: status.plus.and_then(|p| p.has_plus).unwrap_or(false),
        };
        Ok((profile, uid))
    }

    pub(crate) async fn account_avatar(&self, uid: i64) -> Option<String> {
        let response = self.http
            .get("https://login.yandex.ru/info?format=json")
            .header("Authorization", self.auth())
            .timeout(Duration::from_secs(5))
            .send_checked("Аватар Яндекса")
            .await.ok()?;
        let body = crate::network::bounded_text(response, 64 * 1024).await.ok()?;
        let data: serde_json::Value = serde_json::from_str(&body).ok()?;
        if !data.get("id").is_some_and(|id| val_to_id(id).parse() == Ok(uid)) {
            return None;
        }
        avatar(&serde_json::from_value(data).ok()?)
    }
}

#[tokio::test]
async fn id_fallback_requires_the_same_user_and_sends_oauth_only_to_yandex_id() {
    let api = Yandex::new("fixture");
    let result = crate::network::ROUTE_FIXTURE.scope(|req| {
        assert_eq!(req.url().as_str(), "https://login.yandex.ru/info?format=json");
        assert_eq!(req.headers()["authorization"], "OAuth fixture");
        hyper::Response::new(r#"{"id":"1234","default_avatar_id":"1234/abc"}"#).into()
    }, async {
        (api.account_avatar(1234).await, api.account_avatar(9876).await)
    }).await;
    assert_eq!(result.0.as_deref(), Some("https://avatars.yandex.net/get-yapic/1234/abc/islands-200"));
    assert_eq!(result.1, None);
}

#[test]
fn account_avatar_accepts_yandex_id_and_music_formats() {
    let music = serde_json::from_str(r#"{"avatarUri":"//avatars.yandex.net/get-music-content/a/%%"}"#).unwrap();
    assert_eq!(avatar(&music).as_deref(), Some("https://avatars.yandex.net/get-music-content/a/200x200"));
    let template = serde_json::from_str(r#"{"avatarUrl":"avatars.yandex.net/get-yapic/1234/abc/%%"}"#).unwrap();
    assert_eq!(avatar(&template).as_deref(), Some("https://avatars.yandex.net/get-yapic/1234/abc/islands-200"));
    let id = serde_json::from_str(r#"{"avatar_url":"","default_avatar_id":1234}"#).unwrap();
    assert_eq!(avatar(&id).as_deref(), Some("https://avatars.yandex.net/get-yapic/1234/islands-200"));
    let path = serde_json::from_str(r#"{"avatarId":"1234/abc-5678"}"#).unwrap();
    assert_eq!(avatar(&path).as_deref(), Some("https://avatars.yandex.net/get-yapic/1234/abc-5678/islands-200"));
    let empty = serde_json::from_str(r#"{"defaultAvatarId":"1234","isAvatarEmpty":true}"#).unwrap();
    assert_eq!(avatar(&empty), None);
}

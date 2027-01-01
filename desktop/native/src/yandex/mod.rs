use crate::network::CheckedRequest;
mod account;
mod catalog;
mod dto;
mod discovery_filters;
pub use discovery_filters::{Genre, TrackTopic};
mod library;
mod lrc;
mod mixes;
pub use mixes::{Mix, MixTarget, MixPlaylist, MixSection};
mod lyrics;
mod pins;
mod playback;
mod queues;
mod radio;
mod raw;
mod util;
mod upload;
pub(crate) use upload::PreparedUpload;

pub use dto::*;

pub(crate) use lrc::*;
pub(crate) use queues::*;
pub(crate) use raw::*;
pub(crate) use util::*;

pub(crate) const BASE: &str = "https://api.music.yandex.net";
pub(crate) const SIGN_SALT: &str = "XGRlBW9FXlekgbPrRHuSiA";
pub(crate) const LYRICS_SECRET: &str = "p93jhgh689SBReK6ghtw62";
pub(crate) const FILE_INFO_SECRET: &str = "kzqU4XhfCaY6B6JTHODeq5";
pub(crate) const MUSIC_CLIENT: &str = "YandexMusicAndroid/24023621";
pub(crate) const MUSIC_CLIENTS: [&str; 2] = [
    "YandexMusicDesktopAppWindows/5.60.2",
    "YandexMusicDesktopAppWindows/5.13.2",
];
pub(crate) const PROBE_CODECS: [&str; 3] = ["flac", "flac-mp4,flac", "flac,aac,he-aac,mp3"];

use std::sync::OnceLock;
use std::time::Duration;

pub struct Yandex {
    pub(crate) http: reqwest::Client,
    token: String,
}

fn shared_http() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        crate::network::builder()
            .user_agent("Yandex-Music-API")
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(20))
            .pool_max_idle_per_host(8)
            .build()
            .expect("reqwest client")
    })
}

impl Yandex {
    pub fn new(token: &str) -> Self {
        Self {
            http: shared_http().clone(),
            token: token.to_string(),
        }
    }

    pub(crate) fn auth(&self) -> reqwest::header::HeaderValue {
        let mut value = reqwest::header::HeaderValue::from_str(&format!("OAuth {}", self.token))
            .unwrap_or_else(|_| reqwest::header::HeaderValue::from_static("OAuth invalid"));
        value.set_sensitive(true);
        value
    }

    pub(crate) async fn get_result(&self, path: &str) -> Result<serde_json::Value, String> {
        let mut body = self.get_document(path).await?;
        Ok(body
            .get_mut("result")
            .map(serde_json::Value::take)
            .unwrap_or_default())
    }

    pub(crate) async fn get_document(&self, path: &str) -> Result<serde_json::Value, String> {
        let resp = self
            .http
            .get(format!("{BASE}{path}"))
            .header("Authorization", self.auth())
            .header("X-Yandex-Music-Client", MUSIC_CLIENT)
            .header("Accept-Language", "ru")
            .send_checked("Данные Яндекс Музыки")
            .await
            .map_err(|e| e.to_string())?;
        let status = resp.status();
        if status.as_u16() == 401 {
            return Err(if path == "/account/status" {
                "AUTH_REJECTED".into()
            } else {
                "Невалидный токен Яндекс Музыки".into()
            });
        }
        let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if !status.is_success() {
            return Err(format!("Ошибка API Яндекса: {status}"));
        }
        Ok(val)
    }

    pub(crate) async fn post_form(
        &self,
        path: &str,
        params: &[(&str, String)],
    ) -> Result<serde_json::Value, String> {
        let resp = self
            .http
            .post(format!("{BASE}{path}"))
            .header("Authorization", self.auth())
            .header("X-Yandex-Music-Client", MUSIC_CLIENT)
            .form(params)
            .send_checked("Данные Яндекс Музыки")
            .await
            .map_err(|e| e.to_string())?;
        let status = resp.status();
        if status.as_u16() == 401 {
            return Err("Невалидный токен Яндекс Музыки".to_string());
        }
        let body = resp.text().await.map_err(|e| e.to_string())?;
        if !status.is_success() {
            return Err(format!("Ошибка API Яндекса: {status}"));
        }
        let val: serde_json::Value = serde_json::from_str(&body).unwrap_or(serde_json::Value::Null);
        Ok(val
            .get("result")
            .cloned()
            .unwrap_or(serde_json::Value::Null))
    }

    async fn post_value(
        &self,
        path: &str,
        body: serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        let mut document = self.post_document(path, body).await?;
        Ok(document
            .get_mut("result")
            .map(serde_json::Value::take)
            .unwrap_or_default())
    }

    async fn post_document(
        &self,
        path: &str,
        body: serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        let resp = self
            .http
            .post(format!("{BASE}{path}"))
            .header("Authorization", self.auth())
            .header("X-Yandex-Music-Client", MUSIC_CLIENT)
            .header("Content-Type", "application/json")
            .json(&body)
            .send_checked("Данные Яндекс Музыки")
            .await
            .map_err(|e| e.to_string())?;
        let status = resp.status();
        if status.as_u16() == 401 {
            return Err("Невалидный токен Яндекс Музыки".to_string());
        }
        let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if !status.is_success() {
            return Err(format!("Ошибка API Яндекса: {status}"));
        }
        Ok(val)
    }

    async fn post_json(&self, path: &str) -> Result<serde_json::Value, String> {
        let resp = self
            .http
            .post(format!("{BASE}{path}"))
            .header("Authorization", self.auth())
            .header("Content-Type", "application/json")
            .body("{}")
            .send_checked("Данные Яндекс Музыки")
            .await
            .map_err(|e| e.to_string())?;
        let status = resp.status();
        if status.as_u16() == 401 {
            return Err("Невалидный токен Яндекс Музыки".to_string());
        }
        let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if !status.is_success() {
            return Err(format!("Ошибка API Яндекса: {status}"));
        }
        match val.get("result") {
            Some(inner) if !inner.is_null() => Ok(inner.clone()),
            _ => Ok(val),
        }
    }

    async fn get_json(&self, path: &str) -> Result<serde_json::Value, String> {
        let resp = self
            .http
            .get(format!("{BASE}{path}"))
            .header("Authorization", self.auth())
            .header("X-Yandex-Music-Client", MUSIC_CLIENT)
            .header("Accept-Language", "ru")
            .send_checked("Данные Яндекс Музыки")
            .await
            .map_err(|e| e.to_string())?;
        let status = resp.status();
        if status.as_u16() == 401 {
            return Err("Невалидный токен Яндекс Музыки".to_string());
        }
        let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if !status.is_success() {
            return Err(format!("Ошибка API Яндекса: {status}"));
        }
        match val.get("result") {
            Some(inner) if !inner.is_null() => Ok(inner.clone()),
            _ => Ok(val),
        }
    }
}

#[test]
fn oauth_header_is_redacted() {
    let value = Yandex::new("mock-secret").auth();
    assert!(value.is_sensitive());
    assert!(!format!("{value:?}").contains("mock-secret"));
}

#[cfg(test)]
mod route_tests;

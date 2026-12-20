use super::*;

impl Yandex {
    pub async fn set_pin(&self, kind: &str, id: &str, pinned: bool) -> Result<(), String> {
        let body = match kind {
            "artist" => serde_json::json!({ "id": id }),
            "wave" => serde_json::json!({ "seeds": "user:onyourwave" }),
            _ => return Err("Неизвестный тип закрепления".into()),
        };
        let method = if pinned { reqwest::Method::PUT } else { reqwest::Method::DELETE };
        self.http.request(method, format!("{BASE}/pin/{kind}"))
            .header("Authorization", self.auth())
            .header("X-Yandex-Music-Client", MUSIC_CLIENT)
            .json(&body)
            .send_checked("Закрепления")
            .await
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

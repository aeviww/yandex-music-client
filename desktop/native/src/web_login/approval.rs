use super::ORIGIN;
use std::time::Duration;

pub(super) async fn approve(
    authorization: reqwest::header::HeaderValue,
    origin: &'static str,
    ticket: String,
    app_token: Option<String>,
) -> Result<u16, reqwest::Error> {
    let response = client(origin)?
        .post(format!("{origin}/auth/desktop/approve"))
        .header("Authorization", authorization)
        .json(&serde_json::json!({ "ticket": ticket, "appToken": app_token }))
        .send()
        .await?;
    Ok(response.status().as_u16())
}

pub(super) async fn connect(
    authorization: reqwest::header::HeaderValue,
    origin: &'static str,
    ticket: String,
    previous_token: Option<String>,
) -> Result<(u16, Option<crate::social::Reply>), reqwest::Error> {
    let device = match std::env::consts::OS {
        "windows" => "Windows",
        "macos" => "macOS",
        _ => "Linux",
    };
    let response = client(origin)?
        .post(format!("{origin}/auth/app/connect"))
        .header("Authorization", authorization)
        .json(&serde_json::json!({ "ticket": ticket, "device": device, "previousToken": previous_token }))
        .send()
        .await?;
    if response.status().as_u16() == 200 {
        Ok((204, Some(response.json().await?)))
    } else {
        Ok((response.status().as_u16(), None))
    }
}

fn client(origin: &str) -> Result<reqwest::Client, reqwest::Error> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(15));
    if origin == ORIGIN {
        client
    } else {
        client.no_proxy()
    }
    .build()
}

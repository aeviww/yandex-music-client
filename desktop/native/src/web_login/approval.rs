use super::ORIGIN;
use std::time::Duration;

pub(super) async fn approve(
    authorization: reqwest::header::HeaderValue,
    origin: &'static str,
    ticket: String,
) -> Result<u16, reqwest::Error> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(15));
    let client = if origin == ORIGIN {
        client
    } else {
        client.no_proxy()
    }
    .build()?;
    let response = client
        .post(format!("{origin}/auth/desktop/approve"))
        .header("Authorization", authorization)
        .json(&serde_json::json!({ "ticket": ticket }))
        .send()
        .await?;
    Ok(if response.status().as_u16() == 204 {
        204
    } else {
        403
    })
}

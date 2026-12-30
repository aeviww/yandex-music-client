use super::ORIGIN;
use std::time::Duration;

pub(super) async fn approve(
    authorization: reqwest::header::HeaderValue,
    ticket: String,
) -> Result<u16, reqwest::Error> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(15))
        .build()?;
    let response = client
        .post(format!("{ORIGIN}/auth/desktop/approve"))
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

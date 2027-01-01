//! The mashiro account in rooms. The site signs a pass for the key of this device, the pass
//! travels sealed with the key of the room, and every guest checks the signature on their own.
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use ed25519_dalek::{Signature, VerifyingKey};
use reqwest::header::HeaderValue;
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Whom the site vouches for.
#[derive(Clone, PartialEq, Debug)]
pub struct Person {
    pub handle: String,
    pub name: String,
    pub avatar: Option<String>,
}

/// How to ask the site for a pass.
#[derive(Clone)]
pub struct Access {
    pub name: String,
    pub origin: &'static str,
    pub token: String,
    pub avatar: bool,
}

pub(super) struct Card {
    pub pass: String,
    pub trusted: [u8; 32],
}

pub(super) async fn prepare(site: &Access, device: &[u8; 32]) -> Result<Card, &'static str> {
    const SILENT: &str = "сайт не ответил";
    let mut builder = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(6));
    if site.origin != crate::web_login::ORIGIN {
        builder = builder.no_proxy();
    }
    let client = builder.build().map_err(|_| SILENT)?;
    let mut bearer = HeaderValue::from_str(&format!("Bearer {}", site.token)).map_err(|_| SILENT)?;
    bearer.set_sensitive(true);
    let ask = client
        .post(format!("{}/auth/app/together", site.origin))
        .header("Authorization", bearer)
        .json(&json!({ "key": hex::encode(device), "avatar": site.avatar }));
    let key = client.get(format!("{}/auth/together-key", site.origin));
    let (pass, key) = tokio::try_join!(read(ask), read(key)).map_err(|()| SILENT)?;
    let trusted = key["key"].as_str().and_then(bytes32).ok_or("сайт прислал непонятный ключ")?;
    let pass = pass["pass"].as_str().ok_or(SILENT)?.to_owned();
    // The site answered for somebody else or signed with another key: such a pass helps nobody.
    verify(&pass, &trusted, device).ok_or("подпись сайта не сошлась")?;
    Ok(Card { pass, trusted })
}

async fn read(request: reqwest::RequestBuilder) -> Result<Value, ()> {
    let response = request.send().await.map_err(|_| ())?;
    if response.status().as_u16() != 200 {
        return Err(());
    }
    response.json().await.map_err(|_| ())
}

fn bytes32(text: &str) -> Option<[u8; 32]> {
    URL_SAFE_NO_PAD.decode(text).ok()?.try_into().ok()
}

/// `device` is the key the guest has proved to the relay: a copied pass does not fit it.
pub(super) fn verify(pass: &str, trusted: &[u8; 32], device: &[u8]) -> Option<Person> {
    #[derive(Deserialize)]
    struct Body {
        aud: String,
        key: String,
        handle: String,
        name: String,
        avatar: Option<String>,
        exp: u64,
    }
    let (body, signature) = pass.split_once('.')?;
    let signature = Signature::from_slice(&URL_SAFE_NO_PAD.decode(signature).ok()?).ok()?;
    VerifyingKey::from_bytes(trusted).ok()?.verify_strict(body.as_bytes(), &signature).ok()?;
    let body: Body = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(body).ok()?).ok()?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    if body.aud != "mashiro-together" || body.exp <= now || body.key != hex::encode(device) {
        return None;
    }
    Some(Person {
        handle: body.handle,
        name: body.name.chars().take(48).collect(),
        avatar: body.avatar.filter(|url| url.starts_with("https://")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn pass(signer: &SigningKey, device: &[u8; 32], aud: &str, exp: u64) -> String {
        let body = URL_SAFE_NO_PAD.encode(
            json!({ "aud": aud, "key": hex::encode(device), "handle": "aeviww", "name": "aeviww", "avatar": null, "exp": exp }).to_string(),
        );
        let signature = URL_SAFE_NO_PAD.encode(signer.sign(body.as_bytes()).to_bytes());
        format!("{body}.{signature}")
    }

    #[test]
    fn only_a_fresh_pass_for_this_device_is_accepted() {
        let site = SigningKey::from_bytes(&[7; 32]);
        let trusted = site.verifying_key().to_bytes();
        let device = [1; 32];
        let later = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() + 60;
        let good = pass(&site, &device, "mashiro-together", later);
        assert_eq!(verify(&good, &trusted, &device).unwrap().handle, "aeviww");
        assert!(verify(&good, &trusted, &[2; 32]).is_none(), "copied by another guest");
        assert!(verify(&good, &SigningKey::from_bytes(&[8; 32]).verifying_key().to_bytes(), &device).is_none());
        assert!(verify(&pass(&site, &device, "mashiro-together", 1), &trusted, &device).is_none(), "expired");
        assert!(verify(&pass(&site, &device, "elsewhere", later), &trusted, &device).is_none());
        for broken in ["", ".", "abc", "a.b", &good[1..]] {
            assert!(verify(broken, &trusted, &device).is_none());
        }
    }
}

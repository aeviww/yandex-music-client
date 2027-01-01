use hkdf::Hkdf;
use rand::rngs::OsRng;
use sha2::Sha256;
use together_crypto::{
    encoding::{array_from_base64, to_base64},
    payload, SALT,
};
use x25519_dalek::{PublicKey, StaticSecret};

const INVITE: &[u8] = b"mashiro-together/invite/v1";

pub(super) fn fresh_secret() -> StaticSecret {
    StaticSecret::random_from_rng(OsRng)
}

pub(super) fn shared_key(secret: &StaticSecret, other: &[u8; 32], info: &[&[u8]]) -> Option<[u8; 32]> {
    let shared = secret.diffie_hellman(&PublicKey::from(*other));
    if !shared.was_contributory() {
        return None;
    }
    let mut key = [0; 32];
    Hkdf::<Sha256>::new(Some(SALT), shared.as_bytes())
        .expand_multi_info(info, &mut key)
        .ok()?;
    Some(key)
}

pub(super) fn seal_for(recipient: &[u8; 32], plain: &[u8]) -> Option<String> {
    let secret = fresh_secret();
    let sender = PublicKey::from(&secret).to_bytes();
    let key = shared_key(&secret, recipient, &[INVITE, &sender, recipient])?;
    Some(format!("{}.{}", to_base64(&sender), payload::seal(&key, plain).ok()?))
}

pub(super) fn open_with(secret: &StaticSecret, sealed: &str) -> Option<Vec<u8>> {
    let (sender, envelope) = sealed.split_once('.')?;
    let sender = array_from_base64::<32>(sender)?;
    let own = PublicKey::from(secret).to_bytes();
    let key = shared_key(secret, &sender, &[INVITE, &sender, &own])?;
    payload::open(&key, envelope).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_recipient_opens_a_box() {
        let friend = fresh_secret();
        let sealed = seal_for(PublicKey::from(&friend).as_bytes(), b"olive canyon").unwrap();
        assert!(!sealed.contains("olive"));
        assert_eq!(open_with(&friend, &sealed).unwrap(), b"olive canyon");
        assert!(open_with(&fresh_secret(), &sealed).is_none());
        for broken in ["", ".", "abc", &sealed[1..], &sealed[..sealed.len() - 4]] {
            assert!(open_with(&friend, broken).is_none());
        }
    }

    #[test]
    fn weak_public_keys_are_rejected() {
        assert!(seal_for(&[0; 32], b"text").is_none());
        assert!(shared_key(&fresh_secret(), &[0; 32], &[]).is_none());
    }
}

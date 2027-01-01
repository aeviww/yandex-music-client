use super::sealed::{fresh_secret, shared_key};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};
use together_crypto::{
    encoding::{array_from_base64, to_base64},
    payload,
};
use x25519_dalek::{PublicKey, StaticSecret};

pub(crate) const TEXT_LIMIT: usize = 500;

const GREETING: &[u8] = b"mashiro-together/chat-key/v1";
const MESSAGE: &[u8] = b"mashiro-together/chat/v1";
const GREETING_LIMIT: u32 = 256;
const BURST: u32 = 8;
const BURST_WINDOW: Duration = Duration::from_secs(5);

struct Reader {
    device: [u8; 32],
    public: [u8; 32],
    inbound: [u8; 32],
    outbound: [u8; 32],
    last: u64,
    window: Instant,
    received: u32,
}

#[derive(Serialize, Deserialize)]
struct Letter {
    n: u64,
    text: String,
}

pub(super) struct Chat {
    identity: SigningKey,
    secret: StaticSecret,
    public: [u8; 32],
    ticket: String,
    id: u64,
    members: HashMap<u64, [u8; 32]>,
    readers: HashMap<u64, Reader>,
    sent: u64,
    greetings: u32,
}

pub(super) enum Heard {
    Greeting,
    Text(String),
}

pub(crate) fn clean(text: &str) -> String {
    let visible: String = text
        .chars()
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .filter(|c| !c.is_control() && !matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .take(TEXT_LIMIT)
        .collect();
    visible.trim().to_owned()
}

fn greeting(ticket: &str, public: &[u8; 32]) -> Vec<u8> {
    [GREETING, ticket.as_bytes(), public].concat()
}

impl Chat {
    pub(super) fn new(identity: SigningKey, ticket: String, id: u64) -> Self {
        let secret = fresh_secret();
        let public = PublicKey::from(&secret).to_bytes();
        Self {
            identity,
            secret,
            public,
            ticket,
            id,
            members: HashMap::new(),
            readers: HashMap::new(),
            sent: 0,
            greetings: 0,
        }
    }

    pub(super) fn readers(&self) -> usize {
        self.readers.len()
    }

    pub(super) fn greet(&mut self) -> Option<Value> {
        if self.greetings >= GREETING_LIMIT {
            return None;
        }
        self.greetings += 1;
        let signature = self.identity.sign(&greeting(&self.ticket, &self.public));
        Some(json!({
            "kind": "chat-key",
            "key": to_base64(&self.public),
            "sig": to_base64(&signature.to_bytes()),
        }))
    }

    pub(super) fn set_members(&mut self, members: HashMap<u64, [u8; 32]>) -> Option<Value> {
        self.members = members;
        self.members.remove(&self.id);
        let known = &self.members;
        self.readers.retain(|id, reader| known.get(id) == Some(&reader.device));
        if self.greetings == 0 && !self.members.is_empty() {
            self.greet()
        } else {
            None
        }
    }

    pub(super) fn write(&mut self, text: &str) -> Option<Value> {
        let text = clean(text);
        if text.is_empty() || self.readers.is_empty() {
            return None;
        }
        self.sent += 1;
        let letter = serde_json::to_vec(&Letter { n: self.sent, text }).ok()?;
        let mut boxes = Map::new();
        for (id, reader) in &self.readers {
            boxes.insert(id.to_string(), payload::seal(&reader.outbound, &letter).ok()?.into());
        }
        Some(json!({ "kind": "chat", "to": boxes }))
    }

    pub(super) fn hear(&mut self, from: u64, value: &Value) -> Option<Heard> {
        match value["kind"].as_str()? {
            "chat-key" => self.meet(from, value),
            "chat" => self.read(from, value),
            _ => None,
        }
    }

    fn meet(&mut self, from: u64, value: &Value) -> Option<Heard> {
        let device = *self.members.get(&from)?;
        let public = array_from_base64::<32>(value["key"].as_str()?)?;
        let signature = Signature::from_bytes(&array_from_base64::<64>(value["sig"].as_str()?)?);
        VerifyingKey::from_bytes(&device)
            .ok()?
            .verify_strict(&greeting(&self.ticket, &public), &signature)
            .ok()?;
        if self.readers.get(&from).is_some_and(|reader| reader.public == public) {
            return None;
        }
        let ticket = self.ticket.as_bytes();
        let key = |from: &[u8; 32], to: &[u8; 32]| shared_key(&self.secret, &public, &[MESSAGE, ticket, from, to]);
        let reader = Reader {
            device,
            public,
            inbound: key(&public, &self.public)?,
            outbound: key(&self.public, &public)?,
            last: 0,
            window: Instant::now(),
            received: 0,
        };
        self.readers.insert(from, reader);
        Some(Heard::Greeting)
    }

    fn read(&mut self, from: u64, value: &Value) -> Option<Heard> {
        let reader = self.readers.get_mut(&from)?;
        let envelope = value["to"].get(self.id.to_string())?.as_str()?;
        let letter: Letter = serde_json::from_slice(&payload::open(&reader.inbound, envelope).ok()?).ok()?;
        if letter.n <= reader.last {
            return None;
        }
        reader.last = letter.n;
        if reader.window.elapsed() >= BURST_WINDOW {
            reader.window = Instant::now();
            reader.received = 0;
        }
        reader.received += 1;
        let text = clean(&letter.text);
        (reader.received <= BURST && !text.is_empty()).then_some(Heard::Text(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICKET: &str = "k4m2xq7ptbc3d5f7";

    fn identity(byte: u8) -> SigningKey {
        SigningKey::from_bytes(&[byte; 32])
    }

    fn device(byte: u8) -> [u8; 32] {
        identity(byte).verifying_key().to_bytes()
    }

    fn room() -> HashMap<u64, [u8; 32]> {
        HashMap::from([(1, device(1)), (2, device(2))])
    }

    fn pair() -> (Chat, Chat) {
        let mut host = Chat::new(identity(1), TICKET.into(), 1);
        let mut guest = Chat::new(identity(2), TICKET.into(), 2);
        assert!(host.set_members(HashMap::from([(1, device(1))])).is_none());
        let first = guest.set_members(room()).unwrap();
        host.set_members(room());
        assert!(matches!(host.hear(2, &first), Some(Heard::Greeting)));
        let reply = host.greet().unwrap();
        assert!(matches!(guest.hear(1, &reply), Some(Heard::Greeting)));
        assert!(guest.hear(1, &reply).is_none());
        (host, guest)
    }

    fn text(heard: Option<Heard>) -> Option<String> {
        match heard {
            Some(Heard::Text(text)) => Some(text),
            _ => None,
        }
    }

    #[test]
    fn members_talk_and_the_room_key_reveals_nothing() {
        let (mut host, mut guest) = pair();
        let letter = host.write("  привет\n\u{202e}всем ").unwrap();
        assert!(!letter.to_string().contains("привет"));
        assert_eq!(text(guest.hear(1, &letter)).unwrap(), "привет всем");
        let answer = guest.write("ага").unwrap();
        assert_eq!(text(host.hear(2, &answer)).unwrap(), "ага");
    }

    #[test]
    fn repeated_redirected_and_reflected_messages_are_dropped() {
        let (mut host, mut guest) = pair();
        let first = host.write("раз").unwrap();
        let second = host.write("два").unwrap();
        assert!(guest.hear(1, &second).is_some());
        assert!(guest.hear(1, &second).is_none());
        assert!(guest.hear(1, &first).is_none());
        assert!(guest.hear(3, &host.write("три").unwrap()).is_none());
        let mut reflected = host.write("четыре").unwrap();
        let envelope = reflected["to"]["2"].take();
        reflected["to"] = json!({ "1": envelope });
        assert!(host.hear(2, &reflected).is_none());
    }

    #[test]
    fn a_guest_without_an_account_is_never_a_reader() {
        let (mut host, _) = pair();
        let mut stranger = Chat::new(identity(3), TICKET.into(), 3);
        assert!(host.hear(3, &stranger.greet().unwrap()).is_none());
        assert!(host.hear(2, &stranger.greet().unwrap()).is_none());
        let letter = host.write("секрет").unwrap();
        assert!(letter["to"].get("3").is_none());
        assert!(stranger.hear(1, &letter).is_none());
        assert!(stranger.write("привет").is_none());
    }

    #[test]
    fn keys_belong_to_one_room_and_leave_with_the_member() {
        let (mut host, _) = pair();
        let mut elsewhere = Chat::new(identity(2), "another7ticket22".into(), 2);
        assert!(host.hear(2, &elsewhere.greet().unwrap()).is_none());
        host.set_members(HashMap::from([(1, device(1)), (2, device(4))]));
        assert_eq!(host.readers(), 0);
        assert!(host.write("кто здесь").is_none());
    }

    #[test]
    fn floods_are_cut_and_long_text_is_trimmed() {
        let (mut host, mut guest) = pair();
        let heard = (0..30).filter(|n| guest.hear(1, &host.write(&n.to_string()).unwrap()).is_some()).count();
        assert_eq!(heard, BURST as usize);
        assert_eq!(clean(&"ы".repeat(900)).chars().count(), TEXT_LIMIT);
        assert_eq!(clean("\u{0}\n\t "), "");
    }
}

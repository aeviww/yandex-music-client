use super::*;
use relay::{
    client::{Intent, Options},
    RelayState, RelayStatus,
};
use serde_json::json;
use std::time::Duration;

async fn wait(stage: &str, mut predicate: impl FnMut() -> bool) {
    tokio::time::timeout(Duration::from_secs(12), async {
        while !predicate() {
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("Relay timed out during {stage}"));
}

fn relay_address() -> String {
    let address = std::env::var("MASHIRO_NATIVE_TEST_RELAY").expect("Set loopback relay URL");
    let url = url::Url::parse(&address).unwrap();
    assert_eq!(url.host_str(), Some("127.0.0.1"));
    address
}

fn start_proxy_session(
    ctx: Context,
    address: &str,
    invite: &str,
    intent: Intent,
) -> (
    RelayState,
    mpsc::Receiver<Event>,
    tokio::task::JoinHandle<()>,
) {
    let state = RelayState::default();
    let (events, rx) = Events::channel(ctx);
    let (send, orders) = tokio::sync::mpsc::unbounded_channel();
    let epoch = state.begin(send, RelayStatus::default());
    let options = Options {
        address: address.to_owned(),
        invite: invite.to_owned(),
        nick: if intent == Intent::Create {
            "host"
        } else {
            "guest"
        }
        .into(),
        phrase: together_crypto::identity::generate_phrase(12).unwrap(),
        intent,
    };
    let worker = tokio::spawn(relay::client::run(
        events,
        state.clone(),
        options,
        orders,
        epoch,
    ));
    (state, rx, worker)
}

#[tokio::test]
#[ignore = "requires a local relay, FFmpeg and the authorized saved Mashiro account"]
async fn live_account_relay_mp3_roundtrip() {
    let token = crate::key()
        .unwrap()
        .get_password()
        .expect("No saved Mashiro account");
    let api = std::sync::Arc::new(crate::Yandex::new(&token));
    let (_, uid) = api
        .account_status()
        .await
        .expect("Saved Yandex Music session was rejected");
    assert!(uid > 0);

    let fixture = tempfile::tempdir().unwrap();
    let path = fixture.path().join("relay-fixture [424242].mp3");
    let ffmpeg = std::process::Command::new("ffmpeg")
        .args([
            "-nostdin",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "anullsrc=r=44100:cl=stereo",
            "-t",
            "20",
            "-c:a",
            "libmp3lame",
            "-b:a",
            "64k",
        ])
        .arg(&path)
        .output()
        .unwrap();
    assert!(ffmpeg.status.success());
    let address = relay_address();
    let invite = relay::crypto::fresh_invite();
    let create = |intent| {
        let ctx = Context::default();
        let logo = ctx.load_texture(
            "fixture",
            eframe::egui::ColorImage::default(),
            Default::default(),
        );
        let (tx, rx) = mpsc::channel();
        let mut app = App::from_prefs(ctx.clone(), Default::default(), logo, tx, rx);
        app.uid = uid;
        app.login = false;
        app.api = api.clone();
        app.prefs.track_stats = false;
        app.player.muted = true;
        let (relay, events, task) = start_proxy_session(ctx, &address, &invite, intent);
        app.together.transport = Some(Transport::Relay(relay.clone()));
        app.together.events = Some(events);
        (app, relay, task)
    };
    let tick = |app: &mut App| {
        while let Ok(update) = app.rx.try_recv() {
            update(app);
        }
        app.update_together();
        assert!(
            app.together.error.is_none(),
            "Room error: {:?}",
            app.together.error
        );
        assert!(
            app.together.mp3.error.is_none(),
            "MP3 error: {:?}",
            app.together.mp3.error
        );
        assert!(app.error.is_empty(), "Playback error: {}", app.error);
    };
    let (mut host, host_relay, host_task) = create(Intent::Create);
    wait("room creation", || {
        tick(&mut host);
        host_relay.status().is_host()
    })
    .await;
    let (mut guest, guest_relay, guest_task) = create(Intent::Join);
    wait("joining", || {
        tick(&mut host);
        tick(&mut guest);
        host_relay.status().peers.len() == 2 && guest_relay.status().connected
    })
    .await;
    host.prefs.folder = fixture.path().display().to_string();
    host.prefs.together.share_local_mp3 = true;
    let original = format!("local:{}", path.display());
    host.set_room_queue(
        vec![crate::TrackDto {
            id: original.clone(),
            title: "Тест комнаты".into(),
            ..Default::default()
        }],
        0,
    );
    host.play_at(0, 0, false);
    wait("automatic request, upload, download and decoding", || {
        tick(&mut host);
        tick(&mut guest);
        host.playing() && guest.playing() && guest.player.stream_label == "MP3 комнаты"
    })
    .await;
    assert_eq!(host.current().unwrap().id, original);
    assert!(fallback::is_local_alias(&guest.current().unwrap().id));

    host.toggle();
    host.seek_to(3500);
    wait("pause and seek", || {
        tick(&mut host);
        tick(&mut guest);
        !guest.playing() && host.pos().abs_diff(3500) < 500 && guest.pos().abs_diff(3500) < 1200
    })
    .await;
    host.toggle();
    wait("resume", || {
        tick(&mut host);
        tick(&mut guest);
        guest.playing()
    })
    .await;
    guest.uid = 0;
    let catalog_id = "424242";
    host.player.serial += 1;
    host.set_room_queue(
        vec![
            crate::TrackDto {
                id: catalog_id.into(),
                title: "Тест недоступного трека".into(),
                ..Default::default()
            },
            crate::TrackDto {
                id: "424243".into(),
                ..Default::default()
            },
        ],
        0,
    );
    wait("catalog fallback preserves the queue and track id", || {
        tick(&mut host);
        tick(&mut guest);
        guest.playing()
            && guest.player.stream_label == "MP3 комнаты"
            && guest.current().is_some_and(|track| track.id == catalog_id)
            && guest.player.queue.len() == 2
    })
    .await;
    host.handoff_together(guest_relay.status().self_id);
    wait("handoff", || {
        tick(&mut host);
        tick(&mut guest);
        guest_relay.status().is_host() && host.playing() && guest.playing()
    })
    .await;
    guest.leave_together();
    host.leave_together();
    assert!(!guest.together.active() && guest.current().is_none());
    assert!(!host.together.active());
    tokio::time::timeout(Duration::from_secs(3), async {
        host_task.await.unwrap();
        guest_task.await.unwrap();
    })
    .await
    .unwrap();
}

#[tokio::test]
#[ignore = "requires the Mashiro relay server on a temporary loopback port"]
async fn loopback_relay_room_exchanges_state_and_handoff() {
    use relay::{crypto, Outgoing};

    let address = relay_address();
    let invite = crypto::fresh_invite();
    let start = |intent| start_proxy_session(Context::default(), &address, &invite, intent);
    let (host, host_events, host_task) = start(Intent::Create);
    wait("room creation", || {
        for event in host_events.try_iter() {
            if event.kind.ends_with("closed") {
                panic!(
                    "Relay closed during room creation: {}",
                    event.payload["reason"]
                );
            }
        }
        host.status().is_host()
    })
    .await;
    let (guest, guest_events, guest_task) = start(Intent::Join);
    wait("joining", || {
        for event in guest_events.try_iter() {
            if event.kind.ends_with("closed") {
                panic!("Relay closed during join: {}", event.payload["reason"]);
            }
        }
        host.status().peers.len() == 2 && guest.status().connected
    })
    .await;
    let state = json!({"kind":"state","trackId":"1","paused":true,"positionMs":1500});
    host.send(Outgoing::Payload(Box::new(state.clone())))
        .unwrap();
    wait("playback", || {
        guest_events.try_iter().any(|event| {
            event.kind == "together://relay-message"
                && event.payload["from"] == host.status().self_id
                && event.payload["payload"] == state
        })
    })
    .await;
    host.send(Outgoing::Handoff(guest.status().self_id))
        .unwrap();
    wait("handoff", || {
        guest.status().is_host() && !host.status().is_host()
    })
    .await;
    host.stop();
    guest.stop();
    tokio::time::timeout(Duration::from_secs(3), async {
        host_task.await.unwrap();
        guest_task.await.unwrap();
    })
    .await
    .unwrap();
}

use super::*;
use crate::network::ROUTE_FIXTURE;
use serde_json::json;

fn fixture(req: &reqwest::Request) -> reqwest::Response {
    assert_eq!(req.url().origin().ascii_serialization(), BASE);
    assert_eq!(req.headers()["authorization"], "OAuth fixture");
    let path = req.url().path();
    let body = req.body().and_then(|b| b.as_bytes()).unwrap_or_default();
    let mut status = 200;
    let result = match (req.method().as_str(), path) {
        ("GET", "/users/1/playlists/9" | "/users/1/playlists/8") => json!({
            "revision": 17,"trackCount":2,"tracks":[{"track":{"id":"3","artists":[],"albums":[]}},{"track":{"id":"4","artists":[],"albums":[]}}]
        }),
        (
            "POST",
            "/users/1/playlists/9/change-relative" | "/users/1/playlists/8/change-relative",
        ) => {
            let params: std::collections::HashMap<_, _> =
                url::form_urlencoded::parse(body).collect();
            assert_eq!(params["revision"], "17");
            let diff: serde_json::Value = serde_json::from_str(&params["diff"]).unwrap();
            assert!(diff[0]["op"].is_string());
            if path.contains("/8/") {
                status = 409;
            }
            json!(true)
        }
        ("POST", "/users/1/likes/artists/add-multiple" | "/users/1/likes/artists/remove") => {
            assert_eq!(body, b"artist-ids=5");
            json!("ok")
        }
        ("POST", "/users/1/playlists/create") => json!({"kind":9}),
        (
            "POST",
            "/users/1/playlists/9/name"
            | "/users/1/playlists/9/visibility"
            | "/users/1/playlists/9/delete",
        ) => json!(true),
        (
            "POST",
            "/users/1/likes/tracks/add-multiple"
            | "/users/1/dislikes/tracks/add-multiple"
            | "/users/1/likes/tracks/remove"
            | "/users/1/dislikes/tracks/remove",
        ) => {
            assert_eq!(body, b"track-ids=3");
            json!(true)
        }
        ("PUT" | "DELETE", "/pin/artist" | "/pin/wave") => json!(true),
        ("POST", "/queues") => json!({"id":"queue"}),
        ("POST", "/queues/queue/update-position") => json!(true),
        ("GET", "/queues/queue") => json!({"tracks":["3"],"currentIndex":0}),
        ("GET", "/tracks") => json!([{"id":"3","artists":[],"albums":[],"available":true}]),
        ("GET", "/landing/skeleton/music_genres") => json!({"blocks":[{"data":{"title":"Фонк","source":{"uri":"/landing-blocks/metatags/phonkgenre/playlists"}}}]}),
        ("GET", "/landing/skeleton/tag_folk") => json!({"blocks":[{"data":{"title":"Азербайджанская","source":{"uri":"/landing-blocks/metatags/azerbaijani/playlists"}}}]}),
        ("GET", "/tags/spring/playlist-ids") => json!({"ids":[{"uid":71,"kind":3},{"uid":72,"kind":5}]}),
        ("POST", "/playlists/list") => {
            assert_eq!(body, b"playlist-ids=71%3A3&playlist-ids=72%3A5");
            json!([{"owner":{"uid":71},"kind":3,"title":"Весна"}])
        }
        ("GET", "/metatags/%D0%91%D0%B5%D0%B3/playlists") => {
            let offset = req.url().query_pairs().find(|(k,_)| k=="offset").unwrap().1;
            let kind = if offset == "0" { 5 } else { 6 };
            json!({"pager":{"total":2},"playlists":[{"uid":72,"kind":kind,"title":"Бег"}]})
        }
        ("GET", "/genres") => json!([{"id":"metal","title":"Метал","radioIcon":{}}]),
        ("POST", "/filters/tracks") => {
            let payload: serde_json::Value = serde_json::from_slice(body).unwrap();
            assert_eq!(payload, json!({"trackIds":["3","4"]}));
            json!({"filters":[{"id":"a","name":"Бодрое","tracks":["4"]}]})
        }
        ("POST", "/rotor/session/new") => {
            let payload: serde_json::Value = serde_json::from_slice(body).unwrap();
            assert_eq!(payload["includeTracksInResponse"], true);
            match payload["seeds"][0].as_str() {
                Some("genre:metal") => json!({"radioSessionId":"metal","sequence":[{"track":{"id":4,"title":"Гроза"}}]}),
                Some("artist:5") => json!({"sequence":[],"radioSessionId":"mock"}),
                _ => panic!("Unexpected station"),
            }
        }
        ("POST", "/rotor/session/mock/tracks") => json!({"sequence":[],"radioSessionId":"mock"}),
        ("POST", "/rotor/station/artist:5/settings2" | "/rotor/station/artist:5/settings3") => {
            status = 404;
            json!(false)
        }
        (
            "POST",
            "/rotor/station/artist:5/settings"
            | "/rotor/session/mock/feedback"
            | "/rotor/station/artist:5/feedback",
        ) => json!(true),
        ("POST", "/wheel/new") => json!({"items":[{"type":"WAVE","data":{"wave":{"name":"Fixture","seeds":["artist:5"]}}}]}),
        _ => panic!("Unexpected route {path}"),
    };
    hyper::Response::builder()
        .status(status)
        .body(json!({"result":result}).to_string())
        .unwrap()
        .into()
}

#[tokio::test]
async fn seasonal_and_activity_playlists() {
    ROUTE_FIXTURE.scope(fixture, async {
        let api = Yandex::new("fixture");
        let popular = api.mix_sections(MixTarget::Genres).await.unwrap();
        assert_eq!(popular[0].target, MixTarget::Meta("phonkgenre".into()));
        let world = api.mix_sections(MixTarget::Genre("folk".into())).await.unwrap();
        assert_eq!(world[0].title, "Азербайджанская");
        let spring = api.mix_playlists(MixTarget::Tag("spring".into())).await.unwrap();
        assert_eq!(spring[0].playlist.owner_uid, Some(71));
        let run = api.mix_playlists(MixTarget::Meta("Бег".into())).await.unwrap();
        assert_eq!(run[0].playlist.kind, 5);
        assert_eq!(run[1].playlist.kind, 6);
    }).await;
}

#[tokio::test]
async fn liked_topics_without_result_wrapper() {
    fn direct(req: &reqwest::Request) -> reqwest::Response {
        assert_eq!(req.url().path(), "/filters/tracks");
        hyper::Response::new(json!({"filters":[{"name":"Рок","tracks":[3]}]}).to_string()).into()
    }
    ROUTE_FIXTURE.scope(direct, async {
        let topics = Yandex::new("fixture").track_topics(vec!["3".into()]).await.unwrap();
        assert_eq!(topics[0].title, "Рок");
        assert!(topics[0].tracks.contains("3"));
    }).await;
}

#[tokio::test]
async fn genre_session_and_liked_topics() {
    ROUTE_FIXTURE.scope(fixture, async {
        let api = Yandex::new("fixture");
        let genres = api.genres().await.unwrap();
        let wave = api.wave_session(&genres[0].seed, None, &[], None, None).await.unwrap();
        assert_eq!(wave.tracks[0].title, "Гроза");
        let topics = api.track_topics(vec!["3".into(), "4".into()]).await.unwrap();
        assert!(topics[0].tracks.contains(&wave.tracks[0].id));
    }).await;
}

#[tokio::test]
async fn playlist_snapshot_and_conflicts() {
    ROUTE_FIXTURE
        .scope(fixture, async {
            let api = Yandex::new("fixture");
            assert_eq!(api.playlist_create(1, "Test", false).await.unwrap().kind, 9);
            api.playlist_rename(1, 9, "Test2").await.unwrap();
            api.playlist_set_visibility(1, 9, false).await.unwrap();
            api.playlist_insert(1, 9, 0, "3", "2").await.unwrap();
            api.playlist_delete(1, 9, 0, "3").await.unwrap();
            assert!(api.playlist_delete(1, 9, 0, "4").await.is_err());
            api.playlist_move(1, 9, 0, 1, &["3".into(), "4".into()])
                .await
                .unwrap();
            assert_eq!(api.playlist_clear(1, 9).await.unwrap(), 2);
            assert!(api
                .playlist_clear(1, 8)
                .await
                .unwrap_err()
                .contains("изменился"));
            api.playlist_remove(1, 9).await.unwrap();
        })
        .await;
}
#[tokio::test]
async fn ratings_pins_queue_and_radio() {
    ROUTE_FIXTURE
        .scope(fixture, async {
            let api = Yandex::new("fixture");
            for flag in [true, false] {
                for dislike in [true, false] {
                    api.set_like(1, "3", dislike, flag).await.unwrap();
                }
                for kind in ["artist", "wave"] {
                    api.set_pin(kind, "5", flag).await.unwrap();
                }
            }
            for action in ["add-multiple", "remove"] {
                let path = format!("/users/1/likes/artists/{action}");
                assert_eq!(
                    api.post_form(&path, &[("artist-ids", "5".into())])
                        .await
                        .unwrap(),
                    "ok"
                );
            }
            let id = api
                .publish_device_queue(
                    "device",
                    &[QueueTrack {
                        id: "3".into(),
                        album_id: None,
                    }],
                    0,
                )
                .await
                .unwrap();
            api.update_device_queue("device", &id, 0).await.unwrap();
            api.read_device_queue("device", &id).await.unwrap();
            let mixes = api.wheel().await.unwrap();
            assert_eq!(mixes[0].station.as_deref(), Some("artist:5"));
            for session in [None, Some("mock")] {
                api.wave_session("artist:5", session, &[], None, None)
                    .await
                    .unwrap();
                api.feedback("artist:5", session, "radioStarted", None, None, None, None)
                    .await
                    .unwrap();
            }
            api.set_station_settings("artist:5", None, None, None)
                .await
                .unwrap();
        })
        .await;
}

fn media_fixture(req: &reqwest::Request) -> reqwest::Response {
    let path = req.url().path();
    if req.url().host_str() == Some("fixture.yandex.net") {
        assert!(!req.headers().contains_key("authorization"));
        return match path {
            "/missing" => hyper::Response::builder()
                .status(404)
                .body("error page")
                .unwrap()
                .into(),
            "/invalid" => hyper::Response::new(
                "<host>fixture.yandex.net</host><path></path><ts>1</ts><s>test</s>",
            )
            .into(),
            _ => panic!("Unexpected media route"),
        };
    }
    assert_eq!(req.url().origin().ascii_serialization(), BASE);
    assert_eq!(req.headers()["authorization"], "OAuth fixture");
    let result = match path {
        "/artists/7/brief-info" => {
            json!({"artist":{"name":"Fixture"},"popularTracks":[{"clipIds":[42,"bad"]}]})
        }
        "/clips" => {
            assert_eq!(req.url().query(), Some("clipIds=42"));
            json!([{"id":42}])
        }
        "/tracks/3/lyrics" => json!({"downloadUrl":"https://fixture.yandex.net/missing"}),
        "/tracks/3/supplement" => json!({"lyrics":{"fullLyrics":"test","textAuthor":"fixture"}}),
        "/tracks/3/download-info" => {
            json!([{"codec":"mp3","downloadInfoUrl":"https://fixture.yandex.net/invalid"}])
        }
        "/get-file-info" => {
            json!({"downloadInfo":{"url":"https://example.org/invalid","codec":"mp3"}})
        }
        _ => panic!("Unexpected API path {path}"),
    };
    hyper::Response::new(json!({"result":result}).to_string()).into()
}

#[tokio::test]
async fn metadata_routes_handle_invalid_responses() {
    ROUTE_FIXTURE
        .scope(media_fixture, async {
            let api = Yandex::new("fixture");
            assert_eq!(api.artist("7").await.unwrap().clips[0]["id"], 42);
            assert_eq!(api.lyrics("3").await.unwrap().writers, ["fixture"]);
            assert!(api.stream("3", "smart_preview").await.is_err());
            assert_eq!(
                api.stream_mp3("3").await.err().unwrap(),
                "Некорректный путь CDN"
            );
        })
        .await;
}

#[tokio::test]
async fn limited_responses_do_not_echo_error_pages() {
    use crate::network::bounded_text;
    let err = hyper::Response::builder()
        .status(403)
        .body("private data")
        .unwrap()
        .into();
    assert!(!bounded_text(err, 20).await.unwrap_err().contains("private"));
    assert!(bounded_text(hyper::Response::new("12345").into(), 4)
        .await
        .is_err());
    assert_eq!(
        bounded_text(hyper::Response::new("1234").into(), 4)
            .await
            .unwrap(),
        "1234"
    );
}

const UPLOADED: &str = "7c1f6a52-0b7e-4f0e-9d53-2b8f1a6c9e10";

/// Documented contract: a delete carries only positions, and a track that
/// belongs to no album has no usable `albumId`.
fn uploaded_fixture(req: &reqwest::Request) -> reqwest::Response {
    let body = req.body().and_then(|b| b.as_bytes()).unwrap_or_default();
    let (status, value) = match (req.method().as_str(), req.url().path()) {
        ("GET", "/users/1/playlists/9") => (200, json!({"result":{
            "revision": 17, "trackCount": 1,
            "tracks": [{"track": {"id": UPLOADED, "title": "Демо", "artists": [], "albums": []}}]
        }})),
        ("POST", "/users/1/playlists/9/change-relative") => {
            let params: std::collections::HashMap<_, _> =
                url::form_urlencoded::parse(body).collect();
            let diff: serde_json::Value = serde_json::from_str(&params["diff"]).unwrap();
            if diff == json!([{"op":"delete","from":0,"to":1}]) {
                (200, json!({"result":{"revision":18}}))
            } else {
                (400, json!({"error":{"name":"validate","message":"bad albumId"}}))
            }
        }
        (method, path) => panic!("Unexpected route {method} {path}"),
    };
    hyper::Response::builder().status(status).body(value.to_string()).unwrap().into()
}

#[tokio::test]
async fn uploaded_track_is_deleted_by_position() {
    ROUTE_FIXTURE.scope(uploaded_fixture, async {
        let api = Yandex::new("fixture");
        api.playlist_delete(1, 9, 0, UPLOADED).await.unwrap();
        let error = api.playlist_insert(1, 9, 0, UPLOADED, UPLOADED).await.unwrap_err();
        assert_eq!(error, "Не удалось изменить плейлист: 400 · bad albumId");
    }).await;
}

fn change_fixture(req: &reqwest::Request) -> reqwest::Response {
    assert_eq!(req.method(), "POST");
    assert_eq!(req.headers()["authorization"], "OAuth fixture");
    assert_eq!(req.headers()["content-type"], "application/json");
    let body: serde_json::Value =
        serde_json::from_slice(req.body().unwrap().as_bytes().unwrap()).unwrap();
    assert_eq!(body, json!({"artist":"Север","title":"Гроза"}));
    let (status, text) = match req.url().path().split('/').nth(3).unwrap() {
        UPLOADED => (200, ""),
        "foreign" => (403, "{}"),
        "missing" => (404, "{}"),
        _ => (400, r#"{"error":{"name":"validate","message":"bad title"}}"#),
    };
    assert!(req.url().path().starts_with("/ugc/tracks/") && req.url().path().ends_with("/change"));
    hyper::Response::builder().status(status).body(text.to_owned()).unwrap().into()
}

#[tokio::test]
async fn uploaded_track_details_are_changed() {
    ROUTE_FIXTURE.scope(change_fixture, async {
        let api = Yandex::new("fixture");
        api.ugc_track_change(UPLOADED, " Север ", "Гроза ").await.unwrap();
        assert!(api.ugc_track_change(UPLOADED, " ", "Гроза").await.is_err());
        for (id, text) in [("foreign", "только свой"), ("missing", "не найден"), ("bad", "400 · bad title")] {
            let error = api.ugc_track_change(id, "Север", "Гроза").await.unwrap_err();
            assert!(error.contains(text), "{error}");
        }
    }).await;
}

#[test]
fn uploaded_track_mapping() {
    let map = |value| map_track(&serde_json::from_value::<YTrack>(value).unwrap());
    let own = map(json!({"id":UPLOADED,"title":"Гроза","artists":[],"albums":[{"title":"Демо"}],
        "ugcArtistName":"Север","userInfo":{"uid":1}}));
    assert!(own.uploaded);
    assert_eq!(own.uploader, Some(1));
    assert_eq!(own.artists[0].name, "Север");
    assert_eq!(own.album_id, None);
    assert!(!map(json!({"id":3,"artists":[{"id":5,"name":"А"}]})).uploaded);
}

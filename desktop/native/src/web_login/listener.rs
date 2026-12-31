#[cfg(debug_assertions)]
use super::LOCAL_ORIGIN;
use super::{local_login_enabled, valid_ticket, Request, ORIGIN};
use crate::Update;
use eframe::egui::Context;
use http_body_util::{BodyExt, Full, Limited};
use hyper::{
    body::{Bytes, Incoming},
    server::conn::http1,
    service::service_fn,
    Method, Response,
};
use hyper_util::rt::TokioIo;
use std::{convert::Infallible, sync::mpsc::Sender, time::Duration};
use tokio::{net::TcpListener, sync::oneshot, time::timeout};

const ADDRESS: &str = "127.0.0.1:39761";

pub(crate) fn listen(ctx: Context, tx: Sender<Update>) {
    let local_login = local_login_enabled();
    tokio::spawn(async move {
        let Ok(listener) = TcpListener::bind(ADDRESS).await else {
            return;
        };
        let limit = std::sync::Arc::new(tokio::sync::Semaphore::new(8));
        while let Ok((socket, _)) = listener.accept().await {
            let Ok(permit) = limit.clone().try_acquire_owned() else {
                continue;
            };
            let (ctx, tx) = (ctx.clone(), tx.clone());
            tokio::spawn(async move {
                let _permit = permit;
                let service = service_fn(move |request| {
                    handle(request, ctx.clone(), tx.clone(), local_login)
                });
                let connection = http1::Builder::new()
                    .keep_alive(false)
                    .max_headers(40)
                    .max_buf_size(16384)
                    .timer(hyper_util::rt::TokioTimer::new())
                    .header_read_timeout(Duration::from_secs(8))
                    .serve_connection(TokioIo::new(socket), service);
                let _ = timeout(Duration::from_secs(120), connection).await;
            });
        }
    });
}

async fn handle(
    req: hyper::Request<Incoming>,
    ctx: Context,
    tx: Sender<Update>,
    local_login: bool,
) -> Result<Response<Full<Bytes>>, Infallible> {
    let Some(origin) = trusted_origin(&req, local_login) else {
        return Ok(Response::builder()
            .status(403)
            .header("Cache-Control", "no-store")
            .body(Full::new(Bytes::new()))
            .unwrap());
    };
    let respond = |status: u16| {
        Ok(Response::builder()
            .status(status)
            .header("Access-Control-Allow-Origin", origin)
            .header("Access-Control-Allow-Methods", "POST")
            .header("Access-Control-Allow-Headers", "Content-Type")
            .header("Vary", "Origin")
            .header("Access-Control-Allow-Private-Network", "true")
            .header("Cache-Control", "no-store")
            .body(Full::new(Bytes::new()))
            .unwrap())
    };
    let draft = req.uri().path() == "/theme-draft";
    let theme = req.uri().path() == "/theme";
    let activity = req.uri().path() == "/activity";
    let login_link = req.uri().path() == "/login-link";
    let connect_link = req.uri().path() == "/connect-link";
    if req.method() == Method::OPTIONS {
        return respond(204);
    }
    if req.method() != Method::POST {
        return respond(405);
    }
    let Ok(Ok(data)) = timeout(
        Duration::from_secs(8),
        Limited::new(req.into_body(), 43).collect(),
    )
    .await
    else {
        return respond(400);
    };
    let bytes = data.to_bytes();
    if draft {
        if origin != super::site_origin() { return respond(403); }
        let Some(data) = crate::ui::take_draft(&bytes) else { return respond(404); };
        return Ok(Response::builder()
            .header("Content-Type", "application/json")
            .header("Cache-Control", "no-store")
            .header("Access-Control-Allow-Origin", origin)
            .body(Full::new(Bytes::from(data))).unwrap());
    }
    if activity {
        // Only shows the question about the profile. The answer is given in the app.
        let _ = tx.send(crate::social::opened());
        ctx.request_repaint();
        return respond(202);
    }
    if theme {
        let Ok(id) = String::from_utf8(bytes.to_vec()) else {
            return respond(400);
        };
        if !crate::theme_link::valid(&id) {
            return respond(400);
        }
        let _ = tx.send(Box::new(move |app| {
            app.tray_action("show");
            app.request_theme(id);
        }));
        ctx.request_repaint();
        return respond(202);
    }
    if !valid_ticket(&bytes) {
        return respond(400);
    }
    let ticket = String::from_utf8(bytes.to_vec()).unwrap();
    if login_link || connect_link {
        let mut request = Request::new(origin, ticket, None);
        request.link = connect_link;
        let queued = tx
            .send(Box::new(move |app| {
                if app.web_login.as_ref().is_none_or(Request::finished) {
                    app.web_login = Some(request);
                }
                app.tray_action("show");
            }))
            .is_ok();
        ctx.request_repaint();
        return respond(if queued { 202 } else { 503 });
    }
    let (result, answer) = oneshot::channel();
    let _ = tx.send(Box::new(move |app| {
        if app.login || app.uid <= 0 {
            let _ = result.send(401);
        } else if app.web_login.as_ref().is_some_and(|r| !r.finished()) {
            let _ = result.send(409);
        } else {
            app.web_login = Some(Request::new(origin, ticket, Some(result)));
            app.tray_action("show");
        }
    }));
    ctx.request_repaint();
    respond(answer.await.unwrap_or(403))
}

fn trusted_origin<T>(req: &hyper::Request<T>, local_login: bool) -> Option<&'static str> {
    let single = |key: &str, expected: &str| {
        let mut values = req.headers().get_all(key).iter();
        values.next().is_some_and(|v| v == expected) && values.next().is_none()
    };
    if req.uri().authority().is_some()
        || req.uri().query().is_some()
        || !matches!(req.uri().path(), "/theme" | "/theme-draft" | "/login" | "/login-link" | "/connect-link" | "/activity")
        || !single("host", ADDRESS)
    {
        return None;
    }
    if single("origin", ORIGIN) {
        return Some(ORIGIN);
    }
    #[cfg(debug_assertions)]
    if (matches!(req.uri().path(), "/login-link" | "/connect-link" | "/theme-draft") || (local_login && req.uri().path() == "/login"))
        && single("origin", LOCAL_ORIGIN)
    {
        return Some(LOCAL_ORIGIN);
    }
    let _ = local_login;
    None
}

#[test]
fn desktop_bridge_accepts_only_site_requests() {
    let request = |path: &str| {
        hyper::Request::builder()
            .uri(path)
            .header("host", ADDRESS)
            .header("origin", ORIGIN)
    };
    for path in ["/theme", "/login", "/login-link", "/connect-link", "/activity"] {
        assert_eq!(
            trusted_origin(&request(path).body(()).unwrap(), false),
            Some(ORIGIN)
        );
        assert_eq!(
            trusted_origin(
                &request(path).header("origin", "null").body(()).unwrap(),
                false
            ),
            None
        );
        assert_eq!(
            trusted_origin(
                &request(path).header("host", ADDRESS).body(()).unwrap(),
                false
            ),
            None
        );
    }
    for path in ["/", "/login?test", "https://example.org/theme"] {
        assert_eq!(
            trusted_origin(&request(path).body(()).unwrap(), false),
            None
        );
    }
}

#[test]
fn desktop_bridge_requires_opt_in_and_exact_loopback_origin_for_local_login() {
    let request = |path, origin| {
        hyper::Request::builder()
            .uri(path)
            .header("host", ADDRESS)
            .header("origin", origin)
            .body(())
            .unwrap()
    };
    let local = "http://127.0.0.1:3000";
    assert_eq!(trusted_origin(&request("/login", local), false), None);
    assert_eq!(
        trusted_origin(&request("/login-link", local), false),
        if cfg!(debug_assertions) {
            Some(local)
        } else {
            None
        },
    );
    assert_eq!(
        trusted_origin(&request("/login", local), true),
        if cfg!(debug_assertions) {
            Some(local)
        } else {
            None
        },
    );
    assert_eq!(trusted_origin(&request("/theme", local), true), None);
    assert_eq!(trusted_origin(&request("/activity", local), true), None);
    assert_eq!(
        trusted_origin(&request("/login", "http://127.0.0.1:3001"), true),
        None
    );
    assert_eq!(
        trusted_origin(&request("/login", "https://example.com"), true),
        None
    );
}

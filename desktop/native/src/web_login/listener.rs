use super::{Request, ORIGIN};
use crate::Update;
use eframe::egui::Context;
use http_body_util::{BodyExt, Empty, Limited};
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
                let service = service_fn(move |request| handle(request, ctx.clone(), tx.clone()));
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
) -> Result<Response<Empty<Bytes>>, Infallible> {
    let respond = |status: u16| {
        Ok(Response::builder()
            .status(status)
            .header("Access-Control-Allow-Origin", ORIGIN)
            .header("Access-Control-Allow-Methods", "POST")
            .header("Access-Control-Allow-Headers", "Content-Type")
            .header("Vary", "Origin")
            .header("Access-Control-Allow-Private-Network", "true")
            .header("Cache-Control", "no-store")
            .body(Empty::new())
            .unwrap())
    };
    let theme = req.uri().path() == "/theme";
    if !trusted(&req) {
        return respond(403);
    }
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
    if bytes.len() != 43
        || !bytes
            .iter()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
    {
        return respond(400);
    }
    let ticket = String::from_utf8(bytes.to_vec()).unwrap();
    let (result, answer) = oneshot::channel();
    let _ = tx.send(Box::new(move |app| {
        if app.login || app.uid <= 0 {
            let _ = result.send(401);
        } else if app.web_login.is_some() {
            let _ = result.send(409);
        } else {
            app.web_login = Some(Request { ticket, result });
            app.tray_action("show");
        }
    }));
    ctx.request_repaint();
    respond(answer.await.unwrap_or(403))
}

fn trusted<T>(req: &hyper::Request<T>) -> bool {
    let single = |key: &str, expected: &str| {
        let mut values = req.headers().get_all(key).iter();
        values.next().is_some_and(|v| v == expected) && values.next().is_none()
    };
    req.uri().authority().is_none()
        && req.uri().query().is_none()
        && matches!(req.uri().path(), "/theme" | "/login")
        && single("host", ADDRESS)
        && single("origin", ORIGIN)
}

#[test]
fn desktop_bridge_accepts_only_site_requests() {
    let request = |path: &str| {
        hyper::Request::builder()
            .uri(path)
            .header("host", ADDRESS)
            .header("origin", ORIGIN)
    };
    for path in ["/theme", "/login"] {
        assert!(trusted(&request(path).body(()).unwrap()));
        assert!(!trusted(
            &request(path).header("origin", "null").body(()).unwrap()
        ));
        assert!(!trusted(
            &request(path).header("host", ADDRESS).body(()).unwrap()
        ));
    }
    for path in ["/", "/login?test", "https://example.org/theme"] {
        assert!(!trusted(&request(path).body(()).unwrap()));
    }
}

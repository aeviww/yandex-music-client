use super::{valid_ticket, Request, ORIGIN};

fn parse(url: &str) -> Option<(&'static str, &str, bool)> {
    let (action, path) = url.strip_prefix("mashiro://")?.split_once('/')?;
    let link = match action {
        "login" => false,
        "connect" => true,
        _ => return None,
    };
    let (site, ticket) = path.split_once('/')?;
    let origin = match site {
        "site" => ORIGIN,
        #[cfg(debug_assertions)]
        "local" => super::LOCAL_ORIGIN,
        _ => return None,
    };
    valid_ticket(ticket.as_bytes()).then_some((origin, ticket, link))
}

pub(crate) fn argument() -> Option<Request> {
    let url = std::env::args_os().nth(1)?.into_string().ok()?;
    let (origin, ticket, link) = parse(&url)?;
    let mut request = Request::new(origin, ticket.to_owned(), None);
    request.link = link;
    Some(request)
}

pub(crate) async fn forward() -> bool {
    let Some(request) = argument() else {
        return false;
    };
    let Ok(client) = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(2))
        .build()
    else {
        return false;
    };
    client
        .post(if request.link { "http://127.0.0.1:39761/connect-link" } else { "http://127.0.0.1:39761/login-link" })
        .header("Origin", request.origin)
        .body(request.ticket)
        .send()
        .await
        .is_ok_and(|response| response.status().as_u16() == 202)
}

#[test]
fn login_link_accepts_only_known_destinations_and_exact_tickets() {
    let ticket = "a".repeat(43);
    let site = format!("mashiro://login/site/{ticket}");
    let local = format!("mashiro://login/local/{ticket}");
    assert_eq!(parse(&site), Some((ORIGIN, ticket.as_str(), false)));
    assert_eq!(parse(&format!("mashiro://connect/site/{ticket}")), Some((ORIGIN, ticket.as_str(), true)));
    assert_eq!(parse(&local).is_some(), cfg!(debug_assertions));
    for url in [
        format!("{site}?extra=1"),
        format!("{site}/extra"),
        format!("mashiro://login/other/{ticket}"),
        format!("mashiro://theme/{ticket}"),
        "mashiro://login/site/short".to_owned(),
    ] {
        assert!(parse(&url).is_none(), "{url}");
    }
}

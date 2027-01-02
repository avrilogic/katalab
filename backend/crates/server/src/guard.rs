//! A page of another site cannot use the session cookie: requests that change something
//! have to come from a page of our own, as far as the browser says where they come from.

use axum::extract::Request;
use axum::http::{HeaderMap, Method, StatusCode, Uri, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

pub async fn own_pages_only(request: Request, next: Next) -> Response {
    match foreign(request.method(), request.uri(), request.headers()) {
        Some(why) => (StatusCode::FORBIDDEN, why).into_response(),
        None => next.run(request).await,
    }
}

/// Why a request comes from somewhere else. Without both headers it is no browser, or an
/// old one on a page of our own.
fn foreign(method: &Method, uri: &Uri, headers: &HeaderMap) -> Option<&'static str> {
    if matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS) {
        return None;
    }
    let get = |name| headers.get(name).map_or("", |v| v.to_str().unwrap_or("?"));
    match get("sec-fetch-site") {
        "" => {}
        "same-origin" | "none" => return None,
        _ => return Some("cross-origin request detected from Sec-Fetch-Site header"),
    }
    let origin = get(header::ORIGIN.as_str());
    let host = uri
        .authority()
        .map_or(get(header::HOST.as_str()), |a| a.as_str());
    let theirs = origin.split_once("://").map_or("", |(_, rest)| rest);
    if origin.is_empty() || (!theirs.is_empty() && theirs == host) {
        return None;
    }
    Some(
        "cross-origin request detected, and/or browser is out of date: Sec-Fetch-Site is missing, and Origin does not match Host",
    )
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderName, HeaderValue};

    use super::*;

    #[test]
    fn who_comes_from_somewhere_else() {
        for (method, said, ok) in [
            (Method::GET, &[("sec-fetch-site", "cross-site")][..], true),
            (Method::POST, &[("sec-fetch-site", "same-origin")], true),
            (Method::POST, &[("sec-fetch-site", "none")], true),
            (Method::POST, &[("sec-fetch-site", "same-site")], false),
            (Method::POST, &[("sec-fetch-site", "cross-site")], false),
            (Method::POST, &[], true),
            (Method::POST, &[("origin", "https://katalab.test")], true),
            (Method::POST, &[("origin", "https://other.test")], false),
            (Method::POST, &[("origin", "null")], false),
        ] {
            let mut headers = HeaderMap::new();
            headers.insert(header::HOST, HeaderValue::from_static("katalab.test"));
            for (name, value) in said {
                headers.insert(
                    HeaderName::from_static(name),
                    HeaderValue::from_static(value),
                );
            }
            let why = foreign(&method, &Uri::from_static("/x"), &headers);
            assert_eq!(why.is_none(), ok, "{method} {said:?}");
        }
    }
}

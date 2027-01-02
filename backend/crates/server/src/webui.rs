//! Serves the built web app. The build copies webui/build into dist/; only dist/.gitkeep is
//! checked in, so everything compiles without it.

use std::borrow::Cow;

use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use rust_embed::{Embed, EmbeddedFile};

#[derive(Embed)]
#[folder = "dist"]
#[exclude = ".gitkeep"]
struct Dist;

/// Finds a file of the app by its path: what is in it, and its type.
pub type Files = fn(&str) -> Option<(Cow<'static, [u8]>, String)>;

/// The built app, or nothing if there is none.
pub fn embedded() -> Option<Files> {
    Dist::get("index.html")?;
    Some(|path| {
        let EmbeddedFile { data, metadata } = Dist::get(path)?;
        let mime = metadata.mimetype();
        let charset = match mime.starts_with("text/") {
            true => "; charset=utf-8",
            false => "",
        };
        Some((data, format!("{mime}{charset}")))
    })
}

fn accepts(headers: &HeaderMap, encoding: &str) -> bool {
    let all = headers.get(header::ACCEPT_ENCODING);
    let all = all.and_then(|v| v.to_str().ok()).unwrap_or_default();
    all.split(',')
        .any(|v| v.split(';').next().unwrap_or_default().trim() == encoding)
}

/// The path of a file without what stands for other characters, `//` and `/./`. None: it goes
/// up, which no address of this app does.
fn plain(path: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(path.len());
    let mut rest = path.as_bytes();
    while let Some((&first, after)) = rest.split_first() {
        let code = after.get(..2).filter(|_| first == b'%');
        let code = code.and_then(|code| std::str::from_utf8(code).ok());
        match code.and_then(|code| u8::from_str_radix(code, 16).ok()) {
            Some(b) => {
                bytes.push(b);
                rest = &after[2..];
            }
            None => {
                bytes.push(first);
                rest = after;
            }
        }
    }
    let path = String::from_utf8_lossy(&bytes);
    if path.split(['/', '\\']).any(|part| part == "..") {
        return None;
    }
    let parts = path.split('/').filter(|part| !matches!(*part, "" | "."));
    Some(parts.collect::<Vec<_>>().join("/"))
}

/// Serves files and answers every other path with index.html, where the app's router takes
/// over.
pub fn serve(files: Files, method: &Method, uri: &Uri, headers: &HeaderMap) -> Response {
    if !matches!(*method, Method::GET | Method::HEAD) {
        return (StatusCode::METHOD_NOT_ALLOWED, "method not allowed\n").into_response();
    }
    let Some(path) = plain(uri.path()) else {
        return (StatusCode::BAD_REQUEST, "invalid URL path\n").into_response();
    };
    let missing = || (StatusCode::NOT_FOUND, "404 page not found\n").into_response();
    let set = |mut res: Response, name, value| {
        let value = HeaderValue::from_static(value);
        res.headers_mut().insert(name, value);
        res
    };
    if path != "index.html"
        && let Some((data, mime)) = files(&path)
    {
        // The build has compressed it already (adapter-static).
        let packed = accepts(headers, "br").then(|| files(&format!("{path}.br")));
        let mut res = match packed.flatten() {
            Some((data, _)) => {
                let res = ([(header::CONTENT_TYPE, mime)], data).into_response();
                let res = set(res, header::CONTENT_ENCODING, "br");
                set(res, header::VARY, "Accept-Encoding")
            }
            None => ([(header::CONTENT_TYPE, mime)], data).into_response(),
        };
        if path.starts_with("_app/immutable/") {
            let long = "public, max-age=31536000, immutable";
            res = set(res, header::CACHE_CONTROL, long);
        }
        return res;
    }
    // A file of an older build: not the app, or the browser would read HTML as a script.
    if path.starts_with("_app/") {
        return missing();
    }
    let res = if uri.path().ends_with("/index.html") {
        // The app's router knows no such page.
        let query = uri.query().map(|q| format!("?{q}")).unwrap_or_default();
        let to = [(header::LOCATION, format!("./{query}"))];
        (StatusCode::MOVED_PERMANENTLY, to).into_response()
    } else {
        match files("index.html") {
            Some((data, mime)) => ([(header::CONTENT_TYPE, mime)], data).into_response(),
            None => return missing(),
        }
    };
    set(res, header::CACHE_CONTROL, "no-cache")
}

#[cfg(test)]
mod tests {
    use axum::body::to_bytes;

    use super::*;

    const FILES: Files = |path| {
        let (data, mime) = match path {
            "index.html" => ("the app", "text/html"),
            "favicon.svg" => ("<svg/>", "image/svg+xml"),
            "two words.txt" => ("words", "text/plain"),
            "_app/immutable/chunk.js" => ("js", "text/javascript"),
            "_app/a.js" => ("js", "text/javascript"),
            "_app/a.js.br" => ("packed", "application/octet-stream"),
            _ => return None,
        };
        Some((data.as_bytes().into(), mime.to_owned()))
    };

    async fn get(method: Method, path: &str, accept: &str) -> (u16, HeaderMap, String) {
        let mut headers = HeaderMap::new();
        headers.insert(header::ACCEPT_ENCODING, accept.parse().unwrap());
        let res = serve(FILES, &method, &path.parse().unwrap(), &headers);
        let (parts, body) = res.into_parts();
        let body = to_bytes(body, usize::MAX).await.unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        (parts.status.as_u16(), parts.headers, body)
    }

    fn header<'a>(headers: &'a HeaderMap, name: &str) -> &'a str {
        headers.get(name).map_or("", |v| v.to_str().unwrap())
    }

    #[tokio::test]
    async fn what_the_browser_gets() {
        let long = "public, max-age=31536000, immutable";
        for (path, code, body, cache) in [
            ("/", 200, "the app", "no-cache"),
            ("/rustlings/if1", 200, "the app", "no-cache"),
            ("/../../etc/passwd", 400, "invalid URL path\n", ""),
            ("/%2e%2E/etc/passwd", 400, "invalid URL path\n", ""),
            ("/index.html?x=1", 301, "", "no-cache"),
            ("/favicon.svg", 200, "<svg/>", ""),
            ("/two%20words.txt", 200, "words", ""),
            ("/100%", 200, "the app", "no-cache"),
            ("/_app/immutable/chunk.js", 200, "js", long),
            ("/_app/immutable/old.js", 404, "404 page not found\n", ""),
        ] {
            let (got, headers, says) = get(Method::GET, path, "").await;
            let got = (got, says.as_str(), header(&headers, "cache-control"));
            assert_eq!(got, (code, body, cache), "{path}");
        }
        let (_, headers, _) = get(Method::GET, "/index.html?x=1", "").await;
        assert_eq!(header(&headers, "location"), "./?x=1");
        assert_eq!(get(Method::POST, "/", "").await.0, 405);
    }

    #[tokio::test]
    async fn compressed() {
        for (accept, want) in [
            ("gzip, deflate, br", "packed"),
            ("br;q=1.0, gzip", "packed"),
            ("gzip", "js"),
            ("", "js"),
        ] {
            let (_, headers, body) = get(Method::GET, "/_app/a.js", accept).await;
            assert_eq!(body, want, "{accept}");
            assert_eq!(header(&headers, "content-type"), "text/javascript");
            let is_packed = want == "packed";
            let (encoding, vary) = match is_packed {
                true => ("br", "Accept-Encoding"),
                false => ("", ""),
            };
            assert_eq!(header(&headers, "content-encoding"), encoding, "{accept}");
            assert_eq!(header(&headers, "vary"), vary, "{accept}");
        }
    }
}

//! The API tests (webui/tests/api) run without the web app, so this one puts both together.
//! Nothing here needs a database; /readyz says so.

use std::borrow::Cow;

use axum::body::{Body, to_bytes};
use axum::http::{Request, header};
use katalab_server::{app, config::Config};
use sqlx::postgres::PgPoolOptions;
use tokio::sync::watch;
use tower::ServiceExt;

fn web(path: &str) -> Option<(Cow<'static, [u8]>, String)> {
    (path == "index.html").then(|| (Cow::Borrowed(&b"the app"[..]), "text/html".to_owned()))
}

#[tokio::test]
async fn app_and_api_together() {
    const NOWHERE: &str = "postgres://nobody@127.0.0.1:1/none";
    let cfg = Config::load(|name| (name == "KATALAB_DATABASE_URL").then(|| NOWHERE.to_owned()));
    let cfg = cfg.unwrap();
    let db = PgPoolOptions::new().connect_lazy(NOWHERE);
    let (_stop, stopping) = watch::channel(false);
    let all = app(&cfg, db.unwrap(), Some(web), stopping);
    let router = all.await.unwrap().router;
    for (method, path, code, body) in [
        ("GET", "/", 200, "the app"),
        ("GET", "/rustlings/if1", 200, "the app"),
        ("POST", "/", 405, "method not allowed"),
        ("GET", "/healthz", 200, "ok"),
        ("GET", "/readyz", 503, "database unavailable"),
        (
            "POST",
            "/katalab.v1.AccountService/GetMe",
            401,
            "please sign in",
        ),
    ] {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json");
        let request = request.body(Body::from("{}")).unwrap();
        let answer = router.clone().oneshot(request).await.unwrap();
        assert_eq!(answer.status(), code, "{method} {path}");
        assert_eq!(
            answer.headers()["x-frame-options"],
            "DENY",
            "{method} {path}"
        );
        let text = to_bytes(answer.into_body(), 1 << 20).await.unwrap();
        let text = String::from_utf8_lossy(&text);
        assert!(text.contains(body), "{method} {path}: {text}");
    }
}

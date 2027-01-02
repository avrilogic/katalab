//! An idp for the browser tests (webui/tests/browser/kept.test.ts): the one of idp-kit's
//! own tests, with a page to tell it what comes next. It also makes a database schema for
//! the KataLab that is connected with it. It is in no image.
//!
//! It prints one line of JSON and stops when its input ends.

use std::collections::HashMap;
use std::error::Error;
use std::sync::Arc;

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use idp_kit::testing::TestProvider;
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use tokio::io::AsyncReadExt;
use url::Url;

type Idp = State<Arc<TestProvider>>;

/// The test database of compose.yml.
const DATABASE: &str = "postgres://katalab:katalab@127.0.0.1:5436/katalab_test?sslmode=disable";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let database = std::env::var("KATALAB_TEST_DATABASE_URL").unwrap_or_else(|_| DATABASE.into());
    let mut db = PgConnection::connect(&database).await?;
    let schema = format!("t_{}", uuid::Uuid::new_v4().simple());
    let create = format!("CREATE SCHEMA {schema}");
    sqlx::query(AssertSqlSafe(create)).execute(&mut db).await?;
    let mut own = Url::parse(&database)?;
    let options = format!("-c search_path={schema}");
    own.query_pairs_mut().append_pair("options", &options);

    let idp = Arc::new(TestProvider::start().await);
    let control = Router::new()
        .route("/line", get(async |State(idp): Idp| idp.line()))
        .route("/switches", post(switches))
        .route("/approve", post(async |State(idp): Idp| idp.approve()))
        .route("/close", post(close))
        .with_state(idp.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let at = listener.local_addr()?;
    tokio::spawn(async move { axum::serve(listener, control).await });

    let said = serde_json::json!({
        "url": idp.address(), "control": format!("http://{at}"), "database": own.as_str(),
    });
    println!("{said}");
    tokio::io::stdin().read_to_end(&mut Vec::new()).await?;
    let drop = format!("DROP SCHEMA {schema} CASCADE");
    sqlx::query(AssertSqlSafe(drop)).execute(&mut db).await?;
    Ok(())
}

async fn switches(State(idp): Idp, body: Bytes) -> Response {
    match serde_json::from_slice(&body) {
        Ok(switches) => {
            idp.set(switches);
            StatusCode::OK.into_response()
        }
        Err(e) => (StatusCode::BAD_REQUEST, e.to_string()).into_response(),
    }
}

async fn close(State(idp): Idp, Query(q): Query<HashMap<String, String>>) {
    idp.close_account(q.get("sub").map_or("", String::as_str));
}

//! These tests ask a running runner (`docker compose up -d runner`), as the app does, and
//! do not care what it is written in. So they check the same thing on a PC and on the real
//! machine.
//!
//! - `KATALAB_TEST_RUNNER_URL`: where it is, `http://127.0.0.1:8821` without it.
//! - `KATALAB_TEST_RUNNER_TOKEN`: its token, the one for development without it.
//! - `KATALAB_TEST_REQUIRE_RUNNER=1`: without a runner they fail instead of being skipped.

// Every test program takes only a part of this.
#![allow(dead_code)]

use std::sync::Arc;
use std::time::Duration;

use connectrpc::ConnectError;
use connectrpc::client::{CallOptions, ClientConfig, HttpClient};
use http::{HeaderValue, header};
use katalab_api::runner::{
    CheckRequest, CheckResponse, GetStatusRequest, GetStatusResponse, RunnerServiceClient,
};
use tokio::sync::{Mutex, MutexGuard, Semaphore};
use tokio::task::JoinSet;

/// The runner has gone silent: no test waits longer for an answer.
const SILENT: Duration = Duration::from_secs(600);

pub fn env(name: &str, or: &str) -> String {
    let set = std::env::var(name).ok().filter(|v| !v.is_empty());
    set.unwrap_or_else(|| or.to_owned())
}

/// Calls a runner.
#[derive(Clone)]
pub struct Client(RunnerServiceClient<HttpClient>);

pub fn client(token: &str) -> Client {
    let url = env("KATALAB_TEST_RUNNER_URL", "http://127.0.0.1:8821");
    let url = url.parse().expect("KATALAB_TEST_RUNNER_URL is an address");
    let mut bearer = HeaderValue::try_from(format!("Bearer {token}")).expect("a token");
    bearer.set_sensitive(true);
    let config = ClientConfig::new(url).with_default_header(header::AUTHORIZATION, bearer);
    Client(RunnerServiceClient::new(HttpClient::plaintext(), config))
}

impl Client {
    pub async fn check(&self, r: CheckRequest) -> Result<CheckResponse, ConnectError> {
        let call = tokio::time::timeout(SILENT, self.0.check(r)).await;
        Ok(call.expect("an answer of the runner")?.into_owned())
    }

    /// Leaves after a while, whatever the runner does.
    pub async fn check_within(
        &self,
        r: CheckRequest,
        after: Duration,
    ) -> Result<CheckResponse, ConnectError> {
        let options = CallOptions::default().with_timeout(after);
        Ok(self.0.check_with_options(r, options).await?.into_owned())
    }

    pub async fn status(&self) -> Result<GetStatusResponse, ConnectError> {
        let options = CallOptions::default().with_timeout(Duration::from_secs(5));
        let call = self
            .0
            .get_status_with_options(GetStatusRequest::default(), options);
        Ok(call.await?.into_owned())
    }
}

/// The runner, and nobody else asks it: the tests count the sandboxes that are left and the
/// time a run takes, so they go one after the other, as the programs they are in do.
pub struct Runner {
    pub client: Client,
    _alone: MutexGuard<'static, ()>,
}

static ALONE: Mutex<()> = Mutex::const_new(());

/// Without a runner it is `None` and the test is skipped; with
/// `KATALAB_TEST_REQUIRE_RUNNER=1` it fails.
pub async fn runner() -> Option<Runner> {
    let alone = ALONE.lock().await;
    let client = client(&env(
        "KATALAB_TEST_RUNNER_TOKEN",
        "development-only-runner-token-0000",
    ));
    let status = client.status().await;
    if status.as_ref().is_ok_and(|s| s.ready) {
        return Some(Runner {
            client,
            _alone: alone,
        });
    }
    if env("KATALAB_TEST_REQUIRE_RUNNER", "") == "1" {
        panic!("no runner: {status:?}");
    }
    println!("skipped, no runner: {status:?}");
    None
}

impl Runner {
    /// The answer and the output of the last step.
    pub async fn run(&self, r: CheckRequest) -> (CheckResponse, String) {
        let res = self.client.check(r).await.expect("an answer");
        let out = res.steps.last().expect("a step").output.clone();
        (res, out)
    }

    /// Waits until no sandbox is left. Usually that is at once; after a fork bomb under load
    /// Docker can need ten seconds to end one.
    pub async fn empty(&self) -> Result<(), String> {
        let mut left = 0;
        for _ in 0..200 {
            left = self.client.status().await.expect("a status").sandboxes;
            if left == 0 {
                return Ok(());
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        Err(format!("{left} sandboxes are left"))
    }
}

pub fn program(language: &str, source: impl Into<String>) -> CheckRequest {
    CheckRequest {
        language: language.into(),
        source: source.into(),
        ..Default::default()
    }
}

/// Does all the jobs, so many at a time.
pub async fn in_places<F>(places: usize, jobs: impl IntoIterator<Item = F>) -> Vec<F::Output>
where
    F: Future<Output: Send> + Send + 'static,
{
    let places = Arc::new(Semaphore::new(places));
    let mut all = JoinSet::new();
    for job in jobs {
        let places = places.clone();
        all.spawn(async move {
            let _place = places.acquire().await.expect("a place");
            job.await
        });
    }
    all.join_all().await
}

/// What is wrong. A test goes on after the first thing and says them all in the end.
#[derive(Default)]
pub struct Wrong(Vec<String>);

impl Wrong {
    pub fn add(&mut self, what: impl Into<String>) {
        let what = what.into();
        eprintln!("wrong: {what}");
        self.0.push(what);
    }

    pub fn note(&mut self, outcome: Result<(), String>) {
        if let Err(what) = outcome {
            self.add(what);
        }
    }

    #[track_caller]
    pub fn nothing(self) {
        assert!(
            self.0.is_empty(),
            "{} things are wrong:\n{}",
            self.0.len(),
            self.0.join("\n")
        );
    }
}

/// The beginning of a text.
pub fn short(text: &str, chars: usize) -> &str {
    let end = text.char_indices().nth(chars);
    &text[..end.map_or(text.len(), |(at, _)| at)]
}

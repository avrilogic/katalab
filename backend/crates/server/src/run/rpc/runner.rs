//! Calls a katalab-runner.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;

use connectrpc::client::{CallOptions, ClientConfig, HttpClient};
use connectrpc::{ConnectError, ErrorCode, rustls};
use http::{HeaderValue, Uri, header};
use katalab_api::runner as pb;
use katalab_core::kernel::{self, Error, Kind, Result, async_trait, fault, refusal};
use katalab_core::run::{self, Job, Outcome, Status, Step};
use rustls_platform_verifier::ConfigVerifierExt;

/// The limits of a job are the runner's; this only bounds a runner that has gone silent.
const SILENT: Duration = Duration::from_secs(2 * 60);

/// So long a runner may take to say how it is.
const PROMPT: Duration = Duration::from_secs(1);

/// The bytes of an answer. A trace, the longest there is, has two MiB.
const MAX_ANSWER: usize = 16 << 20;

/// The runner at an address.
pub struct Runner {
    calls: pb::RunnerServiceClient<HttpClient>,
    address: String,
    /// It did not answer the last time.
    lost: AtomicBool,
}

impl Runner {
    /// `url` is such as `http://runner:8821`.
    pub fn new(url: &str, token: &str) -> Result<Runner> {
        let at: Uri = url.parse()?;
        // Neither follows an answer to another address nor uses a proxy from the
        // environment: both would be handed the token.
        let client = match at.scheme_str() {
            Some("http") => HttpClient::plaintext(),
            Some("https") => {
                let tls = rustls::ClientConfig::with_platform_verifier()?;
                HttpClient::with_tls(Arc::new(tls))
            }
            _ => return Err(fault(format!("{url:?} is no address of a runner"))),
        };
        let mut token = HeaderValue::try_from(format!("Bearer {token}"))?;
        token.set_sensitive(true);
        let config = ClientConfig::new(at)
            .with_default_max_message_size(MAX_ANSWER)
            .with_default_header(header::AUTHORIZATION, token);
        Ok(Runner {
            calls: pb::RunnerServiceClient::new(client, config),
            address: url.to_owned(),
            lost: AtomicBool::new(false),
        })
    }

    /// Everybody reads only that no runner answers, so the log says which one and why: once,
    /// for it is asked again and again.
    fn lose(&self, e: &ConnectError) {
        if !self.lost.swap(true, Relaxed) {
            tracing::warn!(runner = self.address, error = %e, "a runner is lost");
        }
    }

    /// Only a job that is wrong in itself is a refusal.
    fn said(&self, e: ConnectError) -> Error {
        if e.code == ErrorCode::InvalidArgument {
            return refusal(Kind::Invalid, "the runner refused the source text");
        }
        self.lose(&e);
        e.into()
    }

    fn find(&self) {
        if self.lost.swap(false, Relaxed) {
            tracing::info!(runner = self.address, "a runner is back");
        }
    }
}

fn within(time: Duration) -> CallOptions {
    CallOptions::default().with_timeout(time)
}

#[async_trait]
impl run::Runner for Runner {
    async fn status(&self) -> Result<Status> {
        let asked = pb::GetStatusRequest::default();
        let answer = self.calls.get_status_with_options(asked, within(PROMPT));
        let s = answer.await.inspect_err(|e| self.lose(e))?.into_owned();
        self.find();
        Ok(Status {
            ready: s.ready,
            capacity: usize::try_from(s.capacity).unwrap_or_default(),
            languages: s.languages,
        })
    }

    /// Dropping the future closes the connection; that is how the runner learns that
    /// nobody waits any more.
    async fn check(&self, j: &Job) -> Result<Outcome> {
        let e = &j.exercise;
        let job = pb::CheckRequest {
            language: e.language.clone(),
            source: j.source.clone(),
            has_tests: e.has_tests,
            strict_lints: e.strict_lints,
            files: e.files.clone().into_iter().collect(),
            relax: e.relax.clone(),
            assembly: j.assembly.clone(),
            ..Default::default()
        };
        let answer = self.calls.check_with_options(job, within(SILENT)).await;
        let res = answer.map_err(|e| self.said(e))?.into_owned();
        Ok(Outcome {
            verdict: res.verdict,
            limit: res.limit,
            steps: res.steps.into_iter().map(step).collect(),
            assembly: res.assembly,
            cut: res.cut,
            trace_text: res.trace,
            ..Outcome::default()
        })
    }
}

fn step(s: pb::CheckStep) -> Step {
    let took = s.duration.as_option();
    let took = took.map(|d| kernel::Duration::new(d.seconds, d.nanos));
    Step {
        kind: s.kind,
        output: s.output,
        truncated: s.truncated,
        duration: took.unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::time::Instant;

    use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};
    use katalab_core::run::{Exercise, Runner as _};
    use tokio::net::TcpListener;
    use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
    use tokio::time::timeout;

    use super::*;

    /// Says what happens to it: a job has come, or nobody waits for it any more.
    struct Fake(UnboundedSender<&'static str>);

    struct Waits(UnboundedSender<&'static str>);

    impl Drop for Waits {
        fn drop(&mut self) {
            let _ = self.0.send("left");
        }
    }

    impl pb::RunnerService for Fake {
        async fn check(
            &self,
            ctx: RequestContext,
            r: ServiceRequest<'_, pb::CheckRequest>,
        ) -> ServiceResult<pb::CheckResponse> {
            assert_eq!(ctx.headers()["authorization"], "Bearer a token");
            let r = r.to_owned_message();
            let _ = self.0.send("came");
            match r.source.as_str() {
                "wrong" => return Err(ConnectError::invalid_argument("no")),
                "broken" => return Err(ConnectError::internal("because of a test")),
                "endless" => {
                    let _waits = Waits(self.0.clone());
                    std::future::pending().await
                }
                _ => {}
            }
            assert!(r.has_tests && r.strict_lints);
            let took = buffa_types::google::protobuf::Duration {
                seconds: 1,
                nanos: 500_000_000,
                ..Default::default()
            };
            let step = pb::CheckStep {
                kind: "run".into(),
                output: r.files["a.txt"].clone(),
                truncated: true,
                duration: took.into(),
                ..Default::default()
            };
            Response::ok(pb::CheckResponse {
                verdict: r.language,
                limit: r.relax.concat(),
                steps: vec![step],
                assembly: r.assembly,
                cut: true,
                trace: r.source,
                ..Default::default()
            })
        }

        async fn get_status(
            &self,
            _: RequestContext,
            _: ServiceRequest<'_, pb::GetStatusRequest>,
        ) -> ServiceResult<pb::GetStatusResponse> {
            Response::ok(pb::GetStatusResponse {
                ready: true,
                capacity: 3,
                languages: vec!["go".into()],
                ..Default::default()
            })
        }
    }

    async fn runner() -> (Arc<Runner>, UnboundedReceiver<&'static str>) {
        let (say, said) = unbounded_channel();
        let calls = pb::RunnerServiceExt::register(Arc::new(Fake(say)), connectrpc::Router::new());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let app = calls.into_axum_router();
        tokio::spawn(async move { axum::serve(listener, app).await });
        (Arc::new(Runner::new(&url, "a token").unwrap()), said)
    }

    fn job(source: &str) -> Job {
        // As long as no answer may be that nobody has raised the limit for.
        let long = "x".repeat(5 << 20);
        Job {
            exercise: Exercise {
                language: "rust".into(),
                has_tests: true,
                strict_lints: true,
                files: match source {
                    "x" => [("a.txt".to_owned(), "é".to_owned())].into(),
                    _ => [("a.txt".to_owned(), long)].into(),
                },
                relax: vec!["dead_code".into()],
                ..Exercise::default()
            },
            source: source.into(),
            assembly: "2".into(),
        }
    }

    #[tokio::test]
    async fn a_job_and_its_answer() {
        let (r, _said) = runner().await;
        let res = r.check(&job("x")).await.unwrap();
        let want = Outcome {
            verdict: "rust".into(),
            limit: "dead_code".into(),
            steps: vec![Step {
                kind: "run".into(),
                output: "é".into(),
                truncated: true,
                duration: kernel::Duration::milliseconds(1500),
            }],
            assembly: "2".into(),
            cut: true,
            trace_text: "x".into(),
            ..Outcome::default()
        };
        assert_eq!(res, want);
        let want = Status {
            ready: true,
            capacity: 3,
            languages: vec!["go".into()],
        };
        assert_eq!(r.status().await.unwrap(), want);

        // Only a wrong job is a refusal; anything else means that the runner is lost.
        let mut small = job("x");
        small.source = "wrong".into();
        let wrong = r.check(&small).await.unwrap_err();
        assert!(wrong.is(Kind::Invalid));
        assert_eq!(wrong.to_string(), "the runner refused the source text");
        small.source = "broken".into();
        assert!(r.check(&small).await.unwrap_err().kind().is_none());
    }

    #[derive(Clone, Default)]
    struct Log(Arc<Mutex<Vec<u8>>>);

    impl std::io::Write for Log {
        fn write(&mut self, more: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(more);
            Ok(more.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn the_log_says_why_one_is_lost() {
        let log = Log::default();
        let writer = log.clone();
        let to_log = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .with_ansi(false)
            .with_writer(move || writer.clone());
        let _log = tracing::subscriber::set_default(to_log.finish());
        let said = || {
            let all = std::mem::take(&mut *log.0.lock().unwrap());
            let all = String::from_utf8(all).unwrap();
            all.lines().map(str::to_owned).collect::<Vec<_>>()
        };
        let (r, _said) = runner().await;
        let mut j = job("x");
        j.source = "wrong".into();
        r.check(&j).await.unwrap_err();
        assert!(said().is_empty(), "that is the job's fault");
        j.source = "broken".into();
        for _ in 0..2 {
            r.check(&j).await.unwrap_err();
        }
        let lost = said();
        let all = ["a runner is lost", &r.address, "because of a test"];
        assert!(
            lost.len() == 1 && all.iter().all(|w| lost[0].contains(w)),
            "{lost:?}"
        );
        r.status().await.unwrap();
        r.status().await.unwrap();
        let back = said();
        assert!(
            back.len() == 1 && back[0].contains("a runner is back"),
            "{back:?}"
        );

        let away = Runner::new("http://127.0.0.1:1", "a token").unwrap();
        for _ in 0..2 {
            away.status().await.unwrap_err();
        }
        let lost = said();
        assert!(
            lost.len() == 1 && lost[0].contains("a runner is lost") && !lost[0].contains("token"),
            "{lost:?}"
        );
    }

    /// The sandbox of a run that nobody waits for is needed for others.
    #[tokio::test]
    async fn whoever_leaves_ends_the_run() {
        let (r, mut said) = runner().await;
        let mut endless = job("x");
        endless.source = "endless".into();
        let run = tokio::spawn(async move { r.check(&endless).await });
        let soon = Duration::from_secs(5);
        assert_eq!(timeout(soon, said.recv()).await.unwrap(), Some("came"));
        run.abort();
        assert_eq!(timeout(soon, said.recv()).await.unwrap(), Some("left"));
    }

    #[tokio::test]
    async fn a_silent_one_is_away() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        let asked = Instant::now();
        let e = Runner::new(&url, "t").unwrap().status().await.unwrap_err();
        assert!(e.kind().is_none(), "{e}");
        assert!(asked.elapsed() < Duration::from_secs(3));
        assert!(Runner::new("runner:8821", "t").is_err());
    }
}

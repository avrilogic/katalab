//! Serves RunService, and calls the runners.

pub mod runner;

use std::fmt::Display;
use std::sync::Arc;
use std::time::Instant;

use buffa_types::google::protobuf::Duration;
use connectrpc::{
    ConnectError, Encodable, RequestContext, Response, ServiceRequest, ServiceResult, ServiceStream,
};
use futures_util::{FutureExt, Stream, stream};
use katalab_api::v1 as pb;
use katalab_core::kernel::{self, Actor, Result as Checked, fault};
use katalab_core::run::{
    CaseResult, Outcome, Outlook, REGISTERS, Service, Step, TOO_SLOW, Trace, TraceStep,
    WRONG_ANSWER,
};
use pb::__buffa::oneof::check_solution_response::Event;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::rpcx::{actor, client, to_connect};

#[derive(Clone)]
pub struct Handler {
    pub service: Arc<Service>,
    /// See [`crate::rpcx::client`].
    pub trust_proxy: bool,
}

type Sent = Result<pb::CheckSolutionResponse, ConnectError>;

impl pb::RunService for Handler {
    async fn check_solution(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::CheckSolutionRequest>,
    ) -> ServiceResult<ServiceStream<impl Encodable<pb::CheckSolutionResponse> + Send + use<>>>
    {
        let (service, who) = (self.service.clone(), actor(&ctx)?);
        let address = client(&ctx, self.trust_proxy);
        let r = r.to_owned_message();
        let (to, told) = unbounded_channel();
        let work = async move {
            let last = check(service, &who, &address, r, &to).await;
            let _ = to.send(last.map_err(to_connect));
        };
        // nginx (edgegate) would hold the progress back.
        Ok(Response::stream(beside(work, told)).with_header("X-Accel-Buffering", "no"))
    }

    async fn show_assembly(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::ShowAssemblyRequest>,
    ) -> ServiceResult<pb::ShowAssemblyResponse> {
        let arrived = Instant::now();
        let (who, address) = (actor(&ctx)?, client(&ctx, self.trust_proxy));
        let (exercise, level) = (r.exercise_id, r.level);
        let shown = self
            .service
            .show_assembly(&who, &address, exercise, r.source, level);
        let shown = shown.await;
        let ms = millis(arrived);
        let mut res = shown.map_err(|e| {
            tracing::info!(exercise, level, ms, reason = %e, "assembly without verdict");
            to_connect(e)
        })?;
        let (verdict, bytes) = (&res.verdict, res.assembly.len());
        tracing::info!(exercise, level, ms, verdict, bytes, "assembly");
        Response::ok(pb::ShowAssemblyResponse {
            listing: std::mem::take(&mut res.assembly),
            cut: res.cut,
            result: result(res).into(),
            ..Default::default()
        })
    }
}

/// What the work says. It goes on only while somebody takes that: whoever drops the stream,
/// as a closed page does, drops the work with it.
fn beside<T: Send + 'static>(
    work: impl Future<Output = ()> + Send + 'static,
    told: UnboundedReceiver<T>,
) -> impl Stream<Item = T> + Send + 'static {
    stream::unfold(
        (Box::pin(work.fuse()), told),
        async |(mut work, mut told)| {
            loop {
                tokio::select! {
                    biased;
                    word = told.recv() => return Some((word?, (work, told))),
                    () = &mut work => {} // its last words are still to be taken
                }
            }
        },
    )
}

/// Runs it, tells on the way where it stands, and returns the last word.
async fn check(
    service: Arc<Service>,
    who: &Actor,
    address: &str,
    r: pb::CheckSolutionRequest,
    to: &UnboundedSender<Sent>,
) -> Checked<pb::CheckSolutionResponse> {
    let mut log = Log {
        service: service.clone(),
        exercise: r.exercise_id.clone(),
        guest: who.guest,
        arrived: Instant::now(),
        open: true,
    };
    let progress = |o: Outlook| {
        let gone = |_| fault("the page has gone");
        to.send(Ok(event(standing(o)))).map_err(gone)?;
        Ok(())
    };
    let (exercise, source) = (&r.exercise_id, &r.source);
    let started = std::sync::OnceLock::new();
    let progress = |o: Outlook| {
        if o.position == 0 {
            let _ = started.set(Instant::now());
        }
        progress(o)
    };
    let run = service.check(
        who,
        address,
        exercise,
        source,
        &r.review_for,
        r.submit,
        &progress,
    );
    let res = run.await;
    log.open = false;
    match &res {
        Ok(res) => log.verdict(&res.verdict, started.get().copied()),
        Err(e) => log.without_verdict(e),
    }
    Ok(event(result(res?)))
}

/// What the log hears of a run. Never the source or the output.
struct Log {
    service: Arc<Service>,
    exercise: String,
    guest: bool,
    arrived: Instant,
    /// Nobody knows yet how it ended.
    open: bool,
}

impl Log {
    fn verdict(&self, verdict: &str, started: Option<Instant>) {
        let (exercise, guest) = (&self.exercise, self.guest);
        let (waiting, ms) = (self.service.waiting(), millis(self.arrived));
        let waited = started.map(|s| s.duration_since(self.arrived).as_millis());
        let waited_ms = waited.unwrap_or_default();
        tracing::info!(exercise, guest, waiting, ms, verdict, waited_ms, "run");
    }

    fn without_verdict(&self, reason: &dyn Display) {
        let (exercise, guest) = (&self.exercise, self.guest);
        let (waiting, ms) = (self.service.waiting(), millis(self.arrived));
        tracing::info!(exercise, guest, waiting, ms, %reason, "run without verdict");
    }
}

impl Drop for Log {
    fn drop(&mut self) {
        if self.open {
            self.without_verdict(&"context canceled");
        }
    }
}

fn millis(since: Instant) -> u128 {
    since.elapsed().as_millis()
}

fn event(e: impl Into<Option<Event>>) -> pb::CheckSolutionResponse {
    pb::CheckSolutionResponse {
        event: e.into(),
        ..Default::default()
    }
}

fn standing(o: Outlook) -> Event {
    if o.position == 0 {
        return pb::RunStarted::default().into();
    }
    pb::RunWaiting {
        position: int(o.position),
        estimate: duration(o.starts_in).into(),
        ..Default::default()
    }
    .into()
}

fn int(n: impl TryInto<i32>) -> i32 {
    n.try_into().unwrap_or(i32::MAX)
}

fn duration(d: kernel::Duration) -> Duration {
    Duration {
        seconds: d.whole_seconds(),
        nanos: d.subsec_nanoseconds(),
        ..Default::default()
    }
}

fn verdict(word: &str) -> pb::RunVerdict {
    match word {
        "solved" => pb::RunVerdict::RUN_VERDICT_SOLVED,
        "does_not_compile" => pb::RunVerdict::RUN_VERDICT_DOES_NOT_COMPILE,
        "tests_failed" => pb::RunVerdict::RUN_VERDICT_TESTS_FAILED,
        "lint_failed" => pb::RunVerdict::RUN_VERDICT_LINT_FAILED,
        "program_failed" => pb::RunVerdict::RUN_VERDICT_PROGRAM_FAILED,
        "time_limit" => pb::RunVerdict::RUN_VERDICT_TIME_LIMIT,
        "memory_limit" => pb::RunVerdict::RUN_VERDICT_MEMORY_LIMIT,
        "output_limit" => pb::RunVerdict::RUN_VERDICT_OUTPUT_LIMIT,
        WRONG_ANSWER => pb::RunVerdict::RUN_VERDICT_WRONG_ANSWER,
        TOO_SLOW => pb::RunVerdict::RUN_VERDICT_TOO_SLOW,
        _ => pb::RunVerdict::RUN_VERDICT_UNSPECIFIED,
    }
}

fn kind(word: &str) -> pb::RunStepKind {
    match word {
        "build" => pb::RunStepKind::RUN_STEP_KIND_BUILD,
        "test" => pb::RunStepKind::RUN_STEP_KIND_TEST,
        "lint" => pb::RunStepKind::RUN_STEP_KIND_LINT,
        "run" => pb::RunStepKind::RUN_STEP_KIND_RUN,
        _ => pb::RunStepKind::RUN_STEP_KIND_UNSPECIFIED,
    }
}

/// Turns what the runner answered into the contract.
fn result(res: Outcome) -> pb::RunResult {
    pb::RunResult {
        verdict: verdict(&res.verdict).into(),
        limit: res.limit,
        steps: res.steps.into_iter().map(step).collect(),
        cases: res.cases.into_iter().map(case).collect(),
        passed: int(res.passed),
        total: int(res.total),
        failed: res.failed,
        complexity: res.complexity,
        trace: res.trace.map(trace).into(),
        ..Default::default()
    }
}

fn step(s: Step) -> pb::RunStep {
    pb::RunStep {
        kind: kind(&s.kind).into(),
        output: s.output,
        truncated: s.truncated,
        duration: duration(s.duration).into(),
        ..Default::default()
    }
}

fn case(c: CaseResult) -> pb::RunCase {
    pb::RunCase {
        index: int(c.index),
        example: c.example,
        passed: c.passed,
        shown: c.shown,
        input: c.input,
        expected: c.expected,
        actual: c.actual,
        size: c.size,
        ms: int(c.ms),
        slow: c.slow,
        correct: c.correct,
        ..Default::default()
    }
}

fn trace(t: Trace) -> pb::RunTrace {
    pb::RunTrace {
        steps: t.steps.iter().map(instruction).collect(),
        end: t.end,
        ..Default::default()
    }
}

/// The registers in the order the stepper shows them, the words by address.
fn instruction(s: &TraceStep) -> pb::TraceStep {
    let register = |name: &&str| {
        Some(pb::TraceRegister {
            name: (*name).to_owned(),
            value: *s.registers.get(*name)?,
            ..Default::default()
        })
    };
    let word = |(address, value): (&u64, &u64)| pb::TraceWord {
        address: *address,
        value: *value,
        ..Default::default()
    };
    pb::TraceStep {
        line: int(s.line),
        registers: REGISTERS.iter().filter_map(register).collect(),
        flags: s.flags,
        stack: s.stack.iter().map(word).collect(),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use std::time::Duration as Span;

    use axum::body::{Body, BodyDataStream};
    use axum::http::{Request, header};
    use futures_util::StreamExt;
    use katalab_core::kernel::{Time, Uuid, async_trait};
    use katalab_core::run::{Catalogue, Exercise, Job, Recorder, Runner, Status};
    use tower::ServiceExt;

    use super::*;

    struct Nobody;

    impl Catalogue for Nobody {
        fn exercise(&self, id: &str) -> Option<Exercise> {
            (id == "x").then(Exercise::default)
        }
    }

    #[async_trait]
    impl Recorder for Nobody {
        async fn ran(&self, _: &Actor, _: &str, _: bool, _: &str) -> Checked<()> {
            Ok(())
        }
    }

    /// One place, and a second for every run.
    #[derive(Default)]
    struct Slow(AtomicUsize);

    struct Busy<'a>(&'a AtomicUsize);

    impl Drop for Busy<'_> {
        fn drop(&mut self) {
            self.0.fetch_sub(1, SeqCst);
        }
    }

    #[async_trait]
    impl Runner for Slow {
        async fn status(&self) -> Checked<Status> {
            Ok(Status {
                ready: true,
                capacity: 1,
                languages: vec![],
            })
        }

        async fn check(&self, _: &Job) -> Checked<Outcome> {
            self.0.fetch_add(1, SeqCst);
            let _busy = Busy(&self.0);
            tokio::time::sleep(Span::from_secs(1)).await;
            Ok(Outcome {
                verdict: "solved".into(),
                ..Outcome::default()
            })
        }
    }

    fn app() -> (axum::Router, Arc<Slow>, Arc<Service>) {
        let slow = Arc::new(Slow::default());
        let start = tokio::time::Instant::now();
        let now = Arc::new(move || Time::UNIX_EPOCH + start.elapsed());
        let (nobody, runners) = (Arc::new(Nobody), vec![slow.clone() as Arc<dyn Runner>]);
        let service = Arc::new(Service::new(nobody.clone(), nobody, runners, now));
        let handler = Handler {
            service: service.clone(),
            trust_proxy: false,
        };
        let calls = pb::RunServiceExt::register(Arc::new(handler), connectrpc::Router::new());
        (calls.into_axum_router(), slow, service)
    }

    async fn ask(app: &axum::Router, exercise: &str) -> BodyDataStream {
        let question = format!(r#"{{"exerciseId":"{exercise}","source":"x"}}"#);
        let mut body = vec![0, 0, 0, 0, u8::try_from(question.len()).unwrap()];
        body.extend(question.bytes());
        let someone = Actor {
            id: Uuid::new_v4(),
            ..Actor::default()
        };
        let req = Request::post("/katalab.v1.RunService/CheckSolution")
            .header(header::CONTENT_TYPE, "application/connect+json")
            .extension(someone)
            .body(Body::from(body))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), 200);
        assert_eq!(res.headers()["x-accel-buffering"], "no");
        res.into_body().into_data_stream()
    }

    async fn next(body: &mut BodyDataStream) -> String {
        let message = body.next().await.unwrap().unwrap();
        String::from_utf8(message[5..].to_vec()).unwrap()
    }

    #[tokio::test(start_paused = true)]
    async fn a_run() {
        let (app, slow, service) = app();
        let mut first = ask(&app, "x").await;
        assert_eq!(next(&mut first).await, r#"{"started":{}}"#);
        let mut second = ask(&app, "x").await;
        let waits = r#"{"waiting":{"position":1,"estimate":"2s"}}"#;
        assert_eq!(next(&mut second).await, waits);
        let solved = r#"{"result":{"verdict":"RUN_VERDICT_SOLVED"}}"#;
        assert_eq!(next(&mut first).await, solved);
        assert_eq!(next(&mut first).await, "{}"); // the end of the stream
        assert!(first.next().await.is_none());

        // Whoever closes the page ends the run, wherever it is.
        loop {
            match next(&mut second).await.as_str() {
                r#"{"started":{}}"# => break,
                other => assert!(other.starts_with(r#"{"waiting""#), "{other}"),
            }
        }
        let mut third = ask(&app, "x").await;
        assert!(next(&mut third).await.starts_with(r#"{"waiting""#));
        assert_eq!(service.waiting(), 1);
        drop(third);
        assert_eq!(service.waiting(), 0);
        // The stream is a step ahead of what was read of it.
        let _ = tokio::time::timeout(Span::from_millis(10), second.next()).await;
        assert_eq!(slow.0.load(SeqCst), 1);
        drop(second);
        assert_eq!(slow.0.load(SeqCst), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn a_refusal() {
        let (app, _, _) = app();
        let end = next(&mut ask(&app, "none").await).await;
        assert!(end.contains(r#""code":"not_found""#), "{end}");
        assert!(end.contains("there is no exercise"), "{end}");
    }

    #[test]
    fn what_the_stepper_gets() {
        let step = TraceStep {
            line: 3,
            registers: [("rip", 7), ("rax", 1), ("r8", 2)]
                .map(|(name, v)| (name.to_owned(), v))
                .into(),
            flags: None,
            stack: [(16, 1), (8, 2)].into(),
        };
        let got = result(Outcome {
            verdict: "a word of a newer runner".into(),
            failed: -1,
            trace: Some(Trace {
                steps: vec![step],
                end: "exit".into(),
            }),
            ..Outcome::default()
        });
        assert_eq!(got.verdict, pb::RunVerdict::RUN_VERDICT_UNSPECIFIED);
        assert_eq!(got.failed, -1);
        let trace = got.trace.as_option().unwrap();
        let names = trace.steps[0].registers.iter().map(|r| r.name.as_str());
        assert_eq!(names.collect::<Vec<_>>(), ["rax", "r8", "rip"]);
        let words = trace.steps[0].stack.iter().map(|w| w.address);
        assert_eq!(words.collect::<Vec<_>>(), [8, 16]);
    }
}

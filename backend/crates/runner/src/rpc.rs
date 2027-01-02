//! Serves RunnerService. It translates between protobuf and the core, checks the token and
//! refuses everything while the isolation is not proven.

use std::sync::{Arc, PoisonError, RwLock};

use aws_lc_rs::constant_time::verify_slices_are_equal;
use aws_lc_rs::digest::{SHA256, digest};
use axum::Router;
use axum::http::{HeaderMap, StatusCode, header};
use axum::routing::get;
use buffa_types::google::protobuf::Duration;
use connectrpc::interceptor::RequestHead;
use connectrpc::{
    ConnectError, ConnectRpcService, ErrorCode, Interceptor, Limits, RequestContext, Response,
    ServiceRequest, ServiceResult,
};
use katalab_api::runner as pb;
use katalab_api::runner::RunnerServiceExt;
use katalab_core::check::{Job, Language, Service, Step};
use katalab_core::kernel::{Error, Kind, Result as Checked, refusal};

/// Bytes of one request at most.
const MAX_REQUEST: usize = 256 << 10;

/// Implements `RunnerService`.
pub struct Handler {
    pub service: Service,
    /// Why no job may run; empty if the isolation is proven.
    problem: RwLock<String>,
}

impl Handler {
    /// Until the first proof nothing runs.
    pub fn new(service: Service) -> Handler {
        Handler {
            service,
            problem: RwLock::new("the isolation has not been checked yet".into()),
        }
    }

    /// Notes the outcome of a proof.
    pub fn set_ready<T>(&self, proof: &Checked<T>) {
        let problem = proof.as_ref().err().map(Error::to_string);
        *self.problem.write().unwrap_or_else(PoisonError::into_inner) = problem.unwrap_or_default();
    }

    /// Returns why no job may run, or "".
    pub fn ready(&self) -> String {
        let problem = self.problem.read();
        problem.unwrap_or_else(PoisonError::into_inner).clone()
    }
}

/// Everything that is served.
pub fn router(handler: Arc<Handler>, token: &str) -> Router {
    let limits = Limits::default()
        .with_max_request_body_size(MAX_REQUEST)
        .with_max_message_size(MAX_REQUEST);
    let calls = ConnectRpcService::new(handler.clone().register(connectrpc::Router::new()))
        .with_limits(limits)
        .with_interceptor(RequireToken::new(token));
    let ready = async move || match handler.ready().as_str() {
        "" => (StatusCode::OK, "ok"),
        _ => (StatusCode::SERVICE_UNAVAILABLE, "not ready\n"),
    };
    Router::new()
        .route("/readyz", get(ready))
        .route_service("/katalab.runner.v1.RunnerService/{method}", calls)
}

/// Lets only the backend in.
struct RequireToken {
    /// So that what is compared has the same length, whatever somebody sends.
    want: aws_lc_rs::digest::Digest,
}

impl RequireToken {
    fn new(token: &str) -> RequireToken {
        RequireToken {
            want: digest(&SHA256, format!("Bearer {token}").as_bytes()),
        }
    }

    fn allows(&self, headers: &HeaderMap) -> bool {
        let sent = headers.get(header::AUTHORIZATION);
        let got = digest(&SHA256, sent.map(|v| v.as_bytes()).unwrap_or_default());
        verify_slices_are_equal(got.as_ref(), self.want.as_ref()).is_ok()
    }
}

#[connectrpc::async_trait]
impl Interceptor for RequireToken {
    /// Before anything of the request is read.
    async fn intercept_head(&self, head: &mut RequestHead<'_>) -> Result<(), ConnectError> {
        if self.allows(head.headers()) {
            return Ok(());
        }
        let no = "the runner takes calls from the backend only";
        Err(to_connect(refusal(Kind::Unauthenticated, no)))
    }
}

/// A refusal keeps its text; a fault is logged and answered without details.
fn to_connect(e: Error) -> ConnectError {
    let code = match e.kind() {
        Some(Kind::Invalid) => ErrorCode::InvalidArgument,
        Some(Kind::Unauthenticated) => ErrorCode::Unauthenticated,
        Some(Kind::Exhausted) => ErrorCode::ResourceExhausted,
        Some(Kind::Unavailable) => ErrorCode::Unavailable,
        // There are no others here.
        _ => {
            tracing::error!(error = %e, "request failed");
            return ConnectError::internal("internal error");
        }
    };
    ConnectError::new(code, e.to_string())
}

fn step(s: Step) -> pb::CheckStep {
    let duration = Duration {
        seconds: s.duration.as_secs().cast_signed(),
        nanos: s.duration.subsec_nanos().cast_signed(),
        ..Default::default()
    };
    pb::CheckStep {
        kind: s.kind.as_str().into(),
        exit_code: s.exit_code,
        output: s.output,
        truncated: s.truncated,
        duration: duration.into(),
        ..Default::default()
    }
}

impl pb::RunnerService for Handler {
    /// A caller who leaves drops it, and with it the sandbox.
    async fn check(
        &self,
        _: RequestContext,
        r: ServiceRequest<'_, pb::CheckRequest>,
    ) -> ServiceResult<pb::CheckResponse> {
        let problem = self.ready();
        if !problem.is_empty() {
            let why = format!("the runner is not ready: {problem}");
            return Err(to_connect(refusal(Kind::Unavailable, why)));
        }
        let r = r.to_owned_message();
        let job = Job {
            language: r.language,
            source: r.source,
            has_tests: r.has_tests,
            strict_lints: r.strict_lints,
            files: r.files.into_iter().collect(),
            relax: r.relax,
            assembly: r.assembly,
        };
        let res = self.service.check(&job).await.map_err(to_connect)?;
        let took: u128 = res.steps.iter().map(|s| s.duration.as_millis()).sum();
        let (language, verdict) = (&job.language, res.verdict.as_str());
        // Never the source or the output.
        tracing::info!(language, verdict, ms = took, "checked");
        Response::ok(pb::CheckResponse {
            verdict: verdict.into(),
            limit: res.limit,
            steps: res.steps.into_iter().map(step).collect(),
            assembly: res.assembly,
            cut: res.cut,
            trace: res.trace,
            ..Default::default()
        })
    }

    async fn get_status(
        &self,
        _: RequestContext,
        _: ServiceRequest<'_, pb::GetStatusRequest>,
    ) -> ServiceResult<pb::GetStatusResponse> {
        let mut reason = self.ready();
        let count = self.service.sandboxes.count().await;
        if count.is_err() && reason.is_empty() {
            reason = "the sandbox host does not answer".into();
        }
        Response::ok(pb::GetStatusResponse {
            ready: reason.is_empty(),
            reason,
            capacity: self.service.capacity.try_into().unwrap_or(i32::MAX),
            sandboxes: count.unwrap_or(0).try_into().unwrap_or(i32::MAX),
            languages: Language::ALL.map(|l| l.as_str().to_owned()).to_vec(),
            ..Default::default()
        })
    }
}

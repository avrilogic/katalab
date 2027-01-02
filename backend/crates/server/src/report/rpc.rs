//! Serves ReportService.

use std::sync::Arc;

use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};
use katalab_api::v1 as pb;
use katalab_core::kernel::{self, Uuid, refusal};
use katalab_core::report::{Kind, Report, Service};

use crate::rpcx::{actor, client, to_connect};

pub struct Handler {
    pub service: Arc<Service>,
    /// Takes the client's address from X-Forwarded-For; only behind a proxy that sets it.
    pub trust_proxy: bool,
}

fn kind(k: pb::ReportKind) -> Option<Kind> {
    match k {
        pb::ReportKind::REPORT_KIND_BUG => Some(Kind::Bug),
        pb::ReportKind::REPORT_KIND_IDEA => Some(Kind::Idea),
        pb::ReportKind::REPORT_KIND_QUESTION => Some(Kind::Question),
        pb::ReportKind::REPORT_KIND_UNSPECIFIED => None,
    }
}

impl pb::ReportService for Handler {
    async fn submit_report(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, pb::SubmitReportRequest>,
    ) -> ServiceResult<pb::SubmitReportResponse> {
        let r = request.to_owned_message();
        let request_id = Uuid::parse_str(&r.request_id).map_err(|_| {
            let msg = "the request id must be a UUID";
            to_connect(refusal(kernel::Kind::Invalid, msg))
        })?;
        let details = r.details.into_option().unwrap_or_default();
        let report = Report {
            request_id,
            kind: r.kind.as_known().and_then(kind),
            title: r.title,
            text: r.text,
            contact: r.contact,
            screenshot: r.screenshot,
            page: details.page,
            exercise: details.exercise_id,
            last_result: details.last_result,
            agent: details.browser,
            reporter: None,
        };
        let from = client(&ctx, self.trust_proxy);
        let submitted = self.service.submit(&actor(&ctx)?, &from, report).await;
        Response::ok(pb::SubmitReportResponse {
            number: submitted.map_err(to_connect)?,
            ..Default::default()
        })
    }
}

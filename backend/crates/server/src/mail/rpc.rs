//! Serves MailService.

use std::sync::Arc;

use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};
use katalab_api::v1 as pb;

use super::Service;
use crate::rpcx::{actor, to_connect};

pub struct Handler {
    pub service: Arc<Service>,
}

impl pb::MailService for Handler {
    async fn get_mail_settings(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::GetMailSettingsRequest>,
    ) -> ServiceResult<pb::GetMailSettingsResponse> {
        let s = self.service.show(&actor(&ctx)?).map_err(to_connect)?;
        Response::ok(pb::GetMailSettingsResponse {
            configured: s.configured,
            host: s.host,
            from: s.from,
            ..Default::default()
        })
    }

    async fn send_test_mail(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::SendTestMailRequest>,
    ) -> ServiceResult<pb::SendTestMailResponse> {
        let to = self.service.send_test(&actor(&ctx)?, r.to).await;
        Response::ok(pb::SendTestMailResponse {
            to: to.map_err(to_connect)?,
            ..Default::default()
        })
    }
}

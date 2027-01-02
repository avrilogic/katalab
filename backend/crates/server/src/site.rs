//! Tells the web app what this installation offers.

use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};
use katalab_api::v1 as pb;
use katalab_core::kernel::{Doing, Result, fault};

use crate::rpcx::to_connect;

pub struct Handler {
    /// What stays the same while the service runs.
    pub site: pb::GetSiteResponse,
    /// Reports whether there is one to ask.
    pub tutor: Arc<dyn Fn() -> Doing<Result<bool>> + Send + Sync>,
    /// What the operator's identity provider is called, and where it is if it can keep
    /// accounts. An admin can connect one while the service runs.
    pub idp: Arc<dyn Fn() -> (String, String) + Send + Sync>,
}

impl pb::SiteService for Handler {
    async fn get_site(
        &self,
        _: RequestContext,
        _: ServiceRequest<'_, pb::GetSiteRequest>,
    ) -> ServiceResult<pb::GetSiteResponse> {
        let tutor = (self.tutor)().await.map_err(to_connect)?;
        let (idp, idp_address) = (self.idp)();
        Response::ok(pb::GetSiteResponse {
            tutor,
            idp,
            idp_address,
            ..self.site.clone()
        })
    }
}

/// Reads `imprint.md` and `privacy.md` of a folder; what is not there is empty, and so are
/// both without a folder.
pub fn legal(dir: &str) -> Result<(String, String)> {
    let read = |name: &str| {
        if dir.is_empty() {
            return Ok(String::new());
        }
        let file = Path::new(dir).join(name);
        match std::fs::read_to_string(&file) {
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(String::new()),
            Err(e) => Err(fault(format!("read {}: {e}", file.display()))),
            there => Ok(there?),
        }
    };
    Ok((read("imprint.md")?, read("privacy.md")?))
}

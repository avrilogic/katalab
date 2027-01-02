//! Serves NotificationService. It translates between protobuf and the core and decides
//! nothing. Its contract is not that of the building block (blockify-notify-connect): a way
//! says `admins` where that one names an action.

use std::sync::Arc;

use buffa::EnumValue;
use connectrpc::{ConnectError, RequestContext, Response, ServiceRequest, ServiceResult};
use katalab_api::v1 as pb;
use katalab_core::kernel::{Kind as Refusal, Uuid, refusal};

use super::{Entry, Filter, Kind, Mail, Offer, Preset, Service, Ways};
use crate::rpcx::{actor, id, time, to_connect};

/// So many entries can be marked in one call.
const AT_ONCE: usize = 1000;

pub struct Handler {
    pub service: Arc<Service>,
    pub offer: Offer,
}

fn to_mail(m: Mail) -> EnumValue<pb::MailWay> {
    match m {
        Mail::AtOnce => pb::MailWay::MAIL_WAY_AT_ONCE,
        Mail::Daily => pb::MailWay::MAIL_WAY_DAILY,
        Mail::Never => pb::MailWay::MAIL_WAY_NEVER,
    }
    .into()
}

fn to_preset(p: Preset) -> EnumValue<pb::WaysPreset> {
    match p {
        Preset::Quiet => pb::WaysPreset::WAYS_PRESET_QUIET,
        Preset::All => pb::WaysPreset::WAYS_PRESET_ALL,
        Preset::Own => pb::WaysPreset::WAYS_PRESET_OWN,
    }
    .into()
}

fn to_entry(e: Entry) -> pb::Notification {
    pb::Notification {
        id: e.id.to_string(),
        kind: e.kind,
        title: e.title,
        text: e.text,
        target: e.target,
        at: time(e.at).into(),
        read: e.read,
        ..Default::default()
    }
}

/// Empty is none.
fn some(text: &str) -> Result<Option<Uuid>, ConnectError> {
    match text {
        "" => Ok(None),
        text => id(text).map(Some),
    }
}

impl Handler {
    fn write(&self, w: &Ways) -> Vec<pb::Way> {
        let way = |k: Kind| {
            let (way, label) = (w.way(k), self.offer.kinds.get(&k).cloned());
            let label = label.unwrap_or_default();
            pb::Way {
                kind: k.as_str().to_owned(),
                admins: label.admins,
                listed: way.listed,
                mail: to_mail(way.mail),
                mails: k.mails().iter().map(|m| to_mail(*m)).collect(),
                name: label.name,
                text: label.text,
                ..Default::default()
            }
        };
        Kind::free().map(way).collect()
    }

    async fn count(&self, ctx: &RequestContext) -> Result<i64, ConnectError> {
        self.service.count(&actor(ctx)?).await.map_err(to_connect)
    }
}

impl pb::NotificationService for Handler {
    async fn look_at_bell(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::LookAtBellRequest>,
    ) -> ServiceResult<pb::LookAtBellResponse> {
        Response::ok(pb::LookAtBellResponse {
            count: self.count(&ctx).await?,
            ..Default::default()
        })
    }

    async fn list_notifications(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::ListNotificationsRequest>,
    ) -> ServiceResult<pb::ListNotificationsResponse> {
        let filter = Filter {
            only_new: r.only_new,
            before: some(r.before)?,
        };
        let list = self.service.entries(&actor(&ctx)?, &filter).await;
        let (entries, more) = list.map_err(to_connect)?;
        Response::ok(pb::ListNotificationsResponse {
            entries: entries.into_iter().map(to_entry).collect(),
            more,
            count: self.count(&ctx).await?,
            ..Default::default()
        })
    }

    async fn mark_read(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::MarkReadRequest>,
    ) -> ServiceResult<pb::MarkReadResponse> {
        if r.ids.len() > AT_ONCE {
            let no = refusal(Refusal::Invalid, "these are too many at once");
            return Err(to_connect(no));
        }
        let ids: Result<Vec<Uuid>, _> = r.ids.iter().map(|text| id(text)).collect();
        let (ids, until) = (ids?, some(r.until)?);
        let done = self.service.mark_read(&actor(&ctx)?, &ids, until).await;
        done.map_err(to_connect)?;
        Response::ok(pb::MarkReadResponse {
            count: self.count(&ctx).await?,
            ..Default::default()
        })
    }

    async fn get_ways(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::GetWaysRequest>,
    ) -> ServiceResult<pb::GetWaysResponse> {
        let ways = self.service.ways(&actor(&ctx)?).await.map_err(to_connect)?;
        Response::ok(pb::GetWaysResponse {
            preset: to_preset(ways.preset()),
            ways: self.write(&ways),
            without_mail: self.offer.without_mail,
            always: self.offer.always.clone(),
            ..Default::default()
        })
    }

    async fn choose_preset(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::ChoosePresetRequest>,
    ) -> ServiceResult<pb::ChoosePresetResponse> {
        // None for the empty one, which the core refuses; so with the mail below.
        let preset = Preset::ALL.into_iter().find(|p| to_preset(*p) == r.preset);
        let ways = self.service.choose_preset(&actor(&ctx)?, preset).await;
        let ways = ways.map_err(to_connect)?;
        Response::ok(pb::ChoosePresetResponse {
            preset: to_preset(ways.preset()),
            ways: self.write(&ways),
            ..Default::default()
        })
    }

    async fn choose_way(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::ChooseWayRequest>,
    ) -> ServiceResult<pb::ChooseWayResponse> {
        let mail = Mail::ALL.into_iter().find(|m| to_mail(*m) == r.mail);
        let me = actor(&ctx)?;
        let ways = self.service.choose(&me, r.kind, r.listed, mail).await;
        let ways = ways.map_err(to_connect)?;
        Response::ok(pb::ChooseWayResponse {
            preset: to_preset(ways.preset()),
            ways: self.write(&ways),
            ..Default::default()
        })
    }
}

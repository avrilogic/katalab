//! What admins do.

use std::sync::Arc;

use connectrpc::{ConnectError, RequestContext, Response, ServiceRequest, ServiceResult};
use katalab_api::v1 as pb;
use katalab_core::kernel::Uuid;
use katalab_core::tutor::{
    Function, Kind, Model, Place, Price, Provider, Service, Settings, Sum, Trial, original,
};

use super::parts::{message, picture, place};
use crate::rpcx::{actor, id, time, to_connect};

/// What admins do.
#[derive(Clone)]
pub struct Admin {
    pub service: Arc<Service>,
}

fn kind(k: Kind) -> pb::TutorProviderKind {
    match k {
        Kind::Unknown => pb::TutorProviderKind::TUTOR_PROVIDER_KIND_UNSPECIFIED,
        Kind::Anthropic => pb::TutorProviderKind::TUTOR_PROVIDER_KIND_ANTHROPIC,
        Kind::OpenAi => pb::TutorProviderKind::TUTOR_PROVIDER_KIND_OPENAI,
    }
}

const KINDS: [Kind; 2] = [Kind::Anthropic, Kind::OpenAi];

const PLACES: [Place; 7] = [
    Place::Error,
    Place::Selection,
    Place::Exercise,
    Place::Question,
    Place::Solved,
    Place::ForYou,
    Place::Review,
];

/// An id of a request; empty is none, and so is the nil one.
fn optional(s: &str) -> Result<Option<Uuid>, ConnectError> {
    match s {
        "" => Ok(None),
        s => Ok(Some(id(s)?).filter(|id| !id.is_nil())),
    }
}

fn words(id: Option<Uuid>) -> String {
    id.map(|id| id.to_string()).unwrap_or_default()
}

fn count(n: i64) -> i32 {
    n.try_into().unwrap_or(i32::MAX)
}

fn sums(list: Vec<Sum>) -> Vec<pb::TutorSum> {
    let sum = |s: Sum| pb::TutorSum {
        name: s.name,
        cost: s.cost,
        answers: count(s.answers),
        ..Default::default()
    };
    list.into_iter().map(sum).collect()
}

fn settings(s: &Settings) -> pb::TutorSettings {
    pb::TutorSettings {
        enabled: s.enabled,
        per_minute: s.per_minute,
        per_day: s.per_day,
        per_address_day: s.per_address_day,
        day_budget: s.day_budget,
        month_budget: s.month_budget,
        review_weight: s.review_weight,
        ..Default::default()
    }
}

fn provider(p: Provider) -> pb::TutorProvider {
    pb::TutorProvider {
        id: p.id.to_string(),
        name: p.name,
        kind: kind(p.kind).into(),
        url: p.url,
        has_key: !p.sealed_key.is_empty(),
        enabled: p.enabled,
        ..Default::default()
    }
}

fn model(m: Model) -> pb::TutorModel {
    pb::TutorModel {
        id: m.id.to_string(),
        provider_id: m.provider_id.to_string(),
        name: m.name,
        input_price: m.price.input,
        cached_price: m.price.cached,
        output_price: m.price.output,
        effort: m.effort,
        enabled: m.enabled,
        ..Default::default()
    }
}

fn function(f: Function) -> pb::TutorFunction {
    let original = original(&f.id);
    pb::TutorFunction {
        built_in: !original.is_empty(),
        original,
        id: f.id,
        name: f.name,
        place: place(f.place).into(),
        instructions: f.instructions,
        former: f.former,
        model_id: words(f.model),
        second_model_id: words(f.second),
        max_output: f.max_output,
        admins_only: f.admins_only,
        enabled: f.enabled,
        may_change: f.may_change,
        may_draw: f.may_draw,
        ..Default::default()
    }
}

impl pb::TutorAdminService for Admin {
    async fn get_tutor_admin(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::GetTutorAdminRequest>,
    ) -> ServiceResult<pb::GetTutorAdminResponse> {
        let all = self.service.administration(&actor(&ctx)?).await;
        let (set, books, pictures) = all.map_err(to_connect)?;
        let accounts = books.accounts.into_iter().map(|a| pb::TutorAccountSum {
            account_id: a.id.to_string(),
            email: a.email,
            cost: a.cost,
            answers: count(a.answers),
            blocked: a.blocked,
            ..Default::default()
        });
        let reports = books.reports.into_iter().map(|r| pb::TutorReport {
            message_id: r.message.id.to_string(),
            exercise_id: r.message.exercise_id,
            question: r.question,
            answer: r.message.text,
            created_at: time(r.message.created_at).into(),
            ..Default::default()
        });
        let pictures = pictures.into_iter().map(|p| pb::TutorSavedPicture {
            id: p.id.to_string(),
            exercise_id: p.exercise_id,
            language: p.language,
            about: p.about,
            picture: picture(&p.picture).into(),
            data: p.picture.data(),
            published: p.published,
            shown: p.shown,
            created_at: time(p.created_at).into(),
            ..Default::default()
        });
        Response::ok(pb::GetTutorAdminResponse {
            settings: settings(&set.settings).into(),
            functions: set.all_functions().into_iter().map(function).collect(),
            providers: set.providers.into_iter().map(provider).collect(),
            models: set.models.into_iter().map(model).collect(),
            cost_today: books.today,
            cost_month: books.month,
            days: sums(books.days),
            by_function: sums(books.functions),
            by_model: sums(books.models),
            accounts: accounts.collect(),
            reports: reports.collect(),
            allowed_urls: self.service.allowed.clone(),
            pictures: pictures.collect(),
            ..Default::default()
        })
    }

    async fn save_tutor_settings(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::SaveTutorSettingsRequest>,
    ) -> ServiceResult<pb::SaveTutorSettingsResponse> {
        let s = &r.settings;
        let settings = Settings {
            enabled: s.enabled,
            per_minute: s.per_minute,
            per_day: s.per_day,
            per_address_day: s.per_address_day,
            day_budget: s.day_budget,
            month_budget: s.month_budget,
            review_weight: s.review_weight,
            ..Settings::default()
        };
        let done = self.service.save_settings(&actor(&ctx)?, settings).await;
        done.map_err(to_connect)?;
        Response::ok(pb::SaveTutorSettingsResponse::default())
    }

    async fn save_tutor_provider(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::SaveTutorProviderRequest>,
    ) -> ServiceResult<pb::SaveTutorProviderResponse> {
        let p = &r.provider;
        let provider = Provider {
            id: optional(p.id)?.unwrap_or_default(),
            name: p.name.to_owned(),
            kind: KINDS
                .into_iter()
                .find(|k| p.kind == kind(*k))
                .unwrap_or_default(),
            url: p.url.to_owned(),
            enabled: p.enabled,
            ..Provider::default()
        };
        let id = self
            .service
            .save_provider(&actor(&ctx)?, provider, r.key)
            .await;
        Response::ok(pb::SaveTutorProviderResponse {
            id: id.map_err(to_connect)?.to_string(),
            ..Default::default()
        })
    }

    async fn delete_tutor_provider(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::DeleteTutorProviderRequest>,
    ) -> ServiceResult<pb::DeleteTutorProviderResponse> {
        let done = self.service.delete_provider(&actor(&ctx)?, id(r.id)?).await;
        done.map_err(to_connect)?;
        Response::ok(pb::DeleteTutorProviderResponse::default())
    }

    async fn save_tutor_model(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::SaveTutorModelRequest>,
    ) -> ServiceResult<pb::SaveTutorModelResponse> {
        let m = &r.model;
        let model = Model {
            id: optional(m.id)?.unwrap_or_default(),
            provider_id: id(m.provider_id)?,
            name: m.name.to_owned(),
            price: Price {
                input: m.input_price,
                cached: m.cached_price,
                output: m.output_price,
            },
            effort: m.effort.to_owned(),
            enabled: m.enabled,
        };
        let id = self.service.save_model(&actor(&ctx)?, model).await;
        Response::ok(pb::SaveTutorModelResponse {
            id: id.map_err(to_connect)?.to_string(),
            ..Default::default()
        })
    }

    async fn delete_tutor_model(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::DeleteTutorModelRequest>,
    ) -> ServiceResult<pb::DeleteTutorModelResponse> {
        let done = self.service.delete_model(&actor(&ctx)?, id(r.id)?).await;
        done.map_err(to_connect)?;
        Response::ok(pb::DeleteTutorModelResponse::default())
    }

    async fn save_tutor_function(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::SaveTutorFunctionRequest>,
    ) -> ServiceResult<pb::SaveTutorFunctionResponse> {
        let f = &r.function;
        let function = Function {
            id: f.id.to_owned(),
            name: f.name.to_owned(),
            place: PLACES
                .into_iter()
                .find(|p| f.place == place(*p))
                .unwrap_or_default(),
            instructions: f.instructions.to_owned(),
            model: optional(f.model_id)?,
            second: optional(f.second_model_id)?,
            max_output: f.max_output,
            admins_only: f.admins_only,
            enabled: f.enabled,
            may_change: f.may_change,
            may_draw: f.may_draw,
            ..Function::default()
        };
        let id = self.service.save_function(&actor(&ctx)?, function).await;
        Response::ok(pb::SaveTutorFunctionResponse {
            id: id.map_err(to_connect)?,
            ..Default::default()
        })
    }

    async fn delete_tutor_function(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::DeleteTutorFunctionRequest>,
    ) -> ServiceResult<pb::DeleteTutorFunctionResponse> {
        let done = self.service.delete_function(&actor(&ctx)?, r.id).await;
        done.map_err(to_connect)?;
        Response::ok(pb::DeleteTutorFunctionResponse::default())
    }

    async fn try_tutor(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::TryTutorRequest>,
    ) -> ServiceResult<pb::TryTutorResponse> {
        let trial = Trial {
            model: id(r.model_id)?,
            instructions: r.instructions.to_owned(),
            exercise: r.exercise_id.to_owned(),
            source: r.source.to_owned(),
            question: r.question.to_owned(),
            max_output: r.max_output,
            may_change: r.may_change,
            may_draw: r.may_draw,
        };
        let done = self.service.try_out(&actor(&ctx)?, trial).await;
        let (m, cost) = done.map_err(to_connect)?;
        Response::ok(pb::TryTutorResponse {
            message: message(&m).into(),
            text: m.text,
            cost,
            ..Default::default()
        })
    }

    async fn save_tutor_picture(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::SaveTutorPictureRequest>,
    ) -> ServiceResult<pb::SaveTutorPictureResponse> {
        let (actor, id) = (actor(&ctx)?, optional(r.id)?);
        let id = self
            .service
            .save_picture(&actor, id, r.about, r.language, r.data, r.published);
        Response::ok(pb::SaveTutorPictureResponse {
            id: id.await.map_err(to_connect)?.to_string(),
            ..Default::default()
        })
    }

    async fn delete_tutor_picture(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::DeleteTutorPictureRequest>,
    ) -> ServiceResult<pb::DeleteTutorPictureResponse> {
        let done = self.service.delete_picture(&actor(&ctx)?, id(r.id)?).await;
        done.map_err(to_connect)?;
        Response::ok(pb::DeleteTutorPictureResponse::default())
    }

    async fn block_from_tutor(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::BlockFromTutorRequest>,
    ) -> ServiceResult<pb::BlockFromTutorResponse> {
        let (actor, account) = (actor(&ctx)?, id(r.account_id)?);
        let done = self.service.block(&actor, account, r.blocked).await;
        done.map_err(to_connect)?;
        Response::ok(pb::BlockFromTutorResponse::default())
    }

    async fn dismiss_tutor_report(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::DismissTutorReportRequest>,
    ) -> ServiceResult<pb::DismissTutorReportResponse> {
        let done = self.service.dismiss(&actor(&ctx)?, id(r.message_id)?).await;
        done.map_err(to_connect)?;
        Response::ok(pb::DismissTutorReportResponse::default())
    }
}

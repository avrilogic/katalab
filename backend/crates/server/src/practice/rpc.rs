//! Serves PracticeService. It translates between protobuf and the core and decides nothing.

use std::sync::Arc;

use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};
use katalab_api::v1 as pb;
use katalab_core::practice::{
    Certainty, EntryKind, Language, Level, Listed, Profile, Service, State, Step, Why,
};

use crate::rpcx::{actor, time, to_connect};

#[derive(Clone)]
pub struct Handler {
    pub service: Arc<Service>,
}

impl Handler {
    pub fn new(service: Arc<Service>) -> Handler {
        Handler { service }
    }
}

fn to_level(l: Level) -> pb::ConceptLevel {
    let step = match l.step {
        Step::New => pb::ConceptStep::CONCEPT_STEP_NEW,
        Step::Learning => pb::ConceptStep::CONCEPT_STEP_LEARNING,
        Step::Solid => pb::ConceptStep::CONCEPT_STEP_SOLID,
        Step::Mastered => pb::ConceptStep::CONCEPT_STEP_MASTERED,
    };
    let certainty = match l.certainty {
        Certainty::Low => pb::Certainty::CERTAINTY_LOW,
        Certainty::Medium => pb::Certainty::CERTAINTY_MEDIUM,
        Certainty::High => pb::Certainty::CERTAINTY_HIGH,
    };
    pb::ConceptLevel {
        concept_id: l.concept,
        step: step.into(),
        value: l.value,
        certainty: certainty.into(),
        last_practice: l.last_practice.map(time).into(),
        fading: l.fading,
        reasons: l.reasons,
        ..Default::default()
    }
}

fn to_profile(p: Profile) -> pb::Profile {
    pb::Profile {
        importance: p.importance.into_iter().collect(),
        minutes: p.minutes,
        language: p.language.as_str().to_owned(),
        streak: p.streak,
        ..Default::default()
    }
}

fn to_kind(k: EntryKind) -> pb::TodayKind {
    match k {
        EntryKind::Exercise => pb::TodayKind::TODAY_KIND_EXERCISE,
        EntryKind::Explainer => pb::TodayKind::TODAY_KIND_EXPLAINER,
    }
}

fn to_why(w: Why) -> pb::TodayWhy {
    match w {
        Why::Start => pb::TodayWhy::TODAY_WHY_START,
        Why::Path => pb::TodayWhy::TODAY_WHY_PATH,
        Why::Gap => pb::TodayWhy::TODAY_WHY_GAP,
        Why::Explain => pb::TodayWhy::TODAY_WHY_EXPLAIN,
        Why::Stretch => pb::TodayWhy::TODAY_WHY_STRETCH,
        Why::More => pb::TodayWhy::TODAY_WHY_MORE,
        Why::Again => pb::TodayWhy::TODAY_WHY_REVIEW,
    }
}

fn to_state(s: State) -> pb::TodayState {
    match s {
        State::Open => pb::TodayState::TODAY_STATE_OPEN,
        State::Done => pb::TodayState::TODAY_STATE_DONE,
        State::NotNow => pb::TodayState::TODAY_STATE_NOT_NOW,
        State::Easy => pb::TodayState::TODAY_STATE_TOO_EASY,
    }
}

fn to_today(l: &Listed) -> pb::Today {
    let d = l.day.data();
    let entries = d.entries.iter().map(|e| pb::TodayEntry {
        kind: to_kind(e.kind).into(),
        target: e.target.clone(),
        why: to_why(e.why).into(),
        reason: e.reason.clone(),
        concepts: e.concepts.clone(),
        minutes: e.minutes,
        state: to_state(e.state).into(),
        review_for: e.counts_for.clone(),
        ..Default::default()
    });
    pb::Today {
        day: d.day.clone(),
        entries: entries.collect(),
        minutes: l.minutes,
        note: d.note.clone(),
        version: d.version,
        streak: l.streak,
        done_today: l.done_today,
        ..Default::default()
    }
}

impl pb::PracticeService for Handler {
    async fn get_concept_map(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::GetConceptMapRequest>,
    ) -> ServiceResult<pb::GetConceptMapResponse> {
        let o = self.service.map(&actor(&ctx)?).await.map_err(to_connect)?;
        Response::ok(pb::GetConceptMapResponse {
            levels: o.levels.into_iter().map(to_level).collect(),
            gains: o.gains,
            ..Default::default()
        })
    }

    async fn reset_concept(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::ResetConceptRequest>,
    ) -> ServiceResult<pb::ResetConceptResponse> {
        let done = self.service.reset(&actor(&ctx)?, r.concept_id).await;
        done.map_err(to_connect)?;
        Response::ok(pb::ResetConceptResponse::default())
    }

    async fn note_hint(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::NoteHintRequest>,
    ) -> ServiceResult<pb::NoteHintResponse> {
        let done = self.service.hinted(&actor(&ctx)?, r.exercise_id).await;
        done.map_err(to_connect)?;
        Response::ok(pb::NoteHintResponse::default())
    }

    async fn get_profile(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::GetProfileRequest>,
    ) -> ServiceResult<pb::GetProfileResponse> {
        let p = self.service.profile(&actor(&ctx)?).await;
        let p = p.map_err(to_connect)?;
        Response::ok(pb::GetProfileResponse {
            saved: p.saved(),
            version: p.version,
            profile: to_profile(p).into(),
            ..Default::default()
        })
    }

    async fn save_profile(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::SaveProfileRequest>,
    ) -> ServiceResult<pb::SaveProfileResponse> {
        let r = r.to_owned_message();
        let p = r.profile.into_option().unwrap_or_default();
        let p = Profile {
            importance: p.importance.into_iter().collect(),
            minutes: p.minutes,
            language: Language::parse(&p.language),
            streak: p.streak,
            version: r.version,
        };
        let version = self.service.save_profile(&actor(&ctx)?, &p).await;
        Response::ok(pb::SaveProfileResponse {
            version: version.map_err(to_connect)?,
            ..Default::default()
        })
    }

    async fn get_today(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::GetTodayRequest>,
    ) -> ServiceResult<pb::GetTodayResponse> {
        let l = self.service.today(&actor(&ctx)?, r.day).await;
        Response::ok(pb::GetTodayResponse {
            today: to_today(&l.map_err(to_connect)?).into(),
            ..Default::default()
        })
    }

    async fn change_today_entry(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::ChangeTodayEntryRequest>,
    ) -> ServiceResult<pb::ChangeTodayEntryResponse> {
        // What is no state is none, which the core refuses.
        let mut states = State::ALL.iter().copied();
        let to = states.find(|s| r.state == to_state(*s));
        let (actor, s) = (actor(&ctx)?, &self.service);
        let l = s.change_entry(&actor, r.day, r.index, to, r.version).await;
        Response::ok(pb::ChangeTodayEntryResponse {
            today: to_today(&l.map_err(to_connect)?).into(),
            ..Default::default()
        })
    }

    async fn add_today_entry(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::AddTodayEntryRequest>,
    ) -> ServiceResult<pb::AddTodayEntryResponse> {
        let l = self.service.more(&actor(&ctx)?, r.day, r.version).await;
        Response::ok(pb::AddTodayEntryResponse {
            today: to_today(&l.map_err(to_connect)?).into(),
            ..Default::default()
        })
    }

    async fn get_practice_settings(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::GetPracticeSettingsRequest>,
    ) -> ServiceResult<pb::GetPracticeSettingsResponse> {
        let list = self.service.intervals(&actor(&ctx)?).await;
        Response::ok(pb::GetPracticeSettingsResponse {
            intervals: list.map_err(to_connect)?,
            ..Default::default()
        })
    }

    async fn save_practice_settings(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::SavePracticeSettingsRequest>,
    ) -> ServiceResult<pb::SavePracticeSettingsResponse> {
        let intervals = r.to_owned_message().intervals;
        let (actor, s) = (actor(&ctx)?, &self.service);
        let done = s.save_intervals(&actor, &intervals).await;
        done.map_err(to_connect)?;
        Response::ok(pb::SavePracticeSettingsResponse::default())
    }
}

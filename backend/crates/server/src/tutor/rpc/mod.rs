//! Serves TutorService and TutorAdminService. It translates between protobuf and the core
//! and decides nothing.

use std::sync::{Arc, OnceLock};

use connectrpc::{
    ConnectError, Encodable, RequestContext, Response, ServiceRequest, ServiceResult, ServiceStream,
};
use katalab_api::v1 as pb;
use katalab_core::kernel::{Result, Uuid, async_trait};
use katalab_core::tutor::{Events, Gone, Message, Parts, Question, Service};
use pb::__buffa::oneof::ask_tutor_response::Event;
use tokio::sync::mpsc::{Sender, channel};
use tokio::time::Instant;
use tokio_stream::wrappers::ReceiverStream;

use crate::rpcx::{actor, client, id, to_connect, whole};

mod admin;
mod parts;

pub use admin::Admin;
use parts::{message, place};

/// What members do.
#[derive(Clone)]
pub struct Handler {
    pub service: Arc<Service>,
    /// See [`crate::rpcx::client`].
    pub trust_proxy: bool,
}

type Sent = Result<pb::AskTutorResponse, ConnectError>;

/// So many events wait for a slow page; then the model waits, too.
const AHEAD: usize = 16;

/// The page that asked.
struct Page {
    to: Sender<Sent>,
    first_word: OnceLock<Instant>,
}

impl Page {
    async fn send(&self, event: impl Into<Event>) -> Result<()> {
        let response = pb::AskTutorResponse {
            event: Some(event.into()),
            ..Default::default()
        };
        Ok(self.to.send(Ok(response)).await.map_err(|_| Gone)?)
    }
}

#[async_trait]
impl Events for Page {
    async fn asked(&self, m: &Message) -> Result<()> {
        self.send(Event::Question(message(m).into())).await
    }

    async fn words(&self, w: &str) -> Result<()> {
        self.first_word.get_or_init(Instant::now);
        self.send(Event::Text(w.to_owned())).await
    }

    async fn checking(&self) -> Result<()> {
        self.send(pb::TutorChecking::default()).await
    }

    async fn gone(&self) {
        self.to.closed().await;
    }
}

/// Says for the log how a review went.
fn review_word(p: &Parts) -> &'static str {
    match &p.review {
        _ if p.review_lost => "lost",
        None => "none",
        Some(r) if r.done => "done",
        Some(_) => "open",
    }
}

/// Says for the log how a change went.
fn change_word(p: &Parts) -> &'static str {
    match &p.change {
        _ if p.change_lost => "lost",
        None => "none",
        Some(c) => c.check.map_or("not run", |c| c.as_str()),
    }
}

impl pb::TutorService for Handler {
    async fn get_tutor(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::GetTutorRequest>,
    ) -> ServiceResult<pb::GetTutorResponse> {
        let desk = self.service.open(&actor(&ctx)?, r.exercise_id).await;
        let desk = desk.map_err(to_connect)?;
        let offers = desk.offers.into_iter().map(|f| pb::TutorOffer {
            function_id: f.id,
            name: f.name,
            place: place(f.place).into(),
            ..Default::default()
        });
        let ask_for = desk.ask_for.into_iter().map(|p| pb::TutorRecipient {
            provider_id: p.id.to_string(),
            name: p.name,
            ..Default::default()
        });
        Response::ok(pb::GetTutorResponse {
            offers: offers.collect(),
            ask_for: ask_for.collect(),
            messages: desk.messages.iter().map(message).collect(),
            ..Default::default()
        })
    }

    async fn agree_to_tutor(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::AgreeToTutorRequest>,
    ) -> ServiceResult<pb::AgreeToTutorResponse> {
        let ids: Vec<Uuid> = r
            .provider_ids
            .iter()
            .map(|s| id(s))
            .collect::<Result<_, _>>()?;
        let done = self.service.agree(&actor(&ctx)?, &ids).await;
        done.map_err(to_connect)?;
        Response::ok(pb::AgreeToTutorResponse::default())
    }

    async fn ask_tutor(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::AskTutorRequest>,
    ) -> ServiceResult<ServiceStream<impl Encodable<pb::AskTutorResponse> + Send + use<>>> {
        let arrived = Instant::now();
        let (service, who) = (self.service.clone(), actor(&ctx)?);
        let address = client(&ctx, self.trust_proxy);
        let r = r.to_owned_message();
        let question = Question {
            text: r.question,
            source: r.source,
            verdict: r.verdict,
            output: r.output,
            first: r.first_line,
            last: r.last_line,
        };
        let (to, events) = channel(AHEAD);
        let page = Arc::new(Page {
            to,
            first_word: OnceLock::new(),
        });
        // In a task of its own: if the page goes, what there is of the answer is kept.
        tokio::spawn(async move {
            let (exercise, function) = (r.exercise_id, r.function_id);
            let done = {
                let (page, exercise, function) = (page.clone(), exercise.clone(), function.clone());
                whole(async move {
                    let (exercise, function) = (&exercise, &function);
                    let done = service.ask(&who, &address, exercise, function, question, &*page);
                    done.await
                })
            };
            // Never the question, the code or the answer.
            let (done, ms) = (done.await, arrived.elapsed().as_millis());
            let m = match done {
                Ok(m) => m,
                Err(e) => {
                    tracing::info!(exercise, function, ms, reason = %e, "tutor without answer");
                    if e.cause::<Gone>().is_none() {
                        // Nobody may be there to read it.
                        _ = page.to.send(Err(to_connect(e))).await;
                    }
                    return;
                }
            };
            let first = page.first_word.get();
            tracing::info!(
                exercise,
                function,
                ms,
                first_word_ms = first.map(|f| (*f - arrived).as_millis()),
                incomplete = m.incomplete,
                change = change_word(&m.parts),
                pictures = m.parts.pictures.len(),
                review = review_word(&m.parts),
                "tutor"
            );
            _ = page.send(Event::Answer(message(&m).into())).await;
        });
        // nginx (edgegate) would hold the words back.
        let events = Response::stream(ReceiverStream::new(events));
        Ok(events.with_header("X-Accel-Buffering", "no"))
    }

    async fn clear_tutor(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::ClearTutorRequest>,
    ) -> ServiceResult<pb::ClearTutorResponse> {
        let done = self.service.clear(&actor(&ctx)?, r.exercise_id).await;
        done.map_err(to_connect)?;
        Response::ok(pb::ClearTutorResponse::default())
    }

    async fn keep_tutor_picture(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::KeepTutorPictureRequest>,
    ) -> ServiceResult<pb::KeepTutorPictureResponse> {
        let (actor, message) = (actor(&ctx)?, id(r.message_id)?);
        let done = self.service.keep(&actor, message, r.index).await;
        done.map_err(to_connect)?;
        Response::ok(pb::KeepTutorPictureResponse::default())
    }

    async fn report_tutor(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, pb::ReportTutorRequest>,
    ) -> ServiceResult<pb::ReportTutorResponse> {
        let (actor, message) = (actor(&ctx)?, id(r.message_id)?);
        let done = self.service.report(&actor, message).await;
        done.map_err(to_connect)?;
        Response::ok(pb::ReportTutorResponse::default())
    }
}

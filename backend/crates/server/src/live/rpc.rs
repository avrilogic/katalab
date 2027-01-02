//! Serves LiveService. It translates the hub's events into protobuf and decides nothing.

use std::time::Duration;

use connectrpc::{
    Encodable, RequestContext, Response, ServiceRequest, ServiceResult, ServiceStream,
};
use futures_util::{StreamExt, stream};
use katalab_api::v1 as pb;
use katalab_core::live::{Event, Hub};
use pb::__buffa::oneof::watch_response::Event as Says;
use tokio::time::{Instant, MissedTickBehavior, interval_at, sleep_until};

use crate::rpcx::{self, actor, to_connect};

/// Comes more often than proxies close a quiet connection (nginx: 60 seconds).
pub const HEARTBEAT: Duration = Duration::from_secs(25);
/// Of a stream. Then the page comes again and its session is checked again, in case it has
/// ended in the meantime.
pub const LIFETIME: Duration = Duration::from_secs(30 * 60);

pub struct Handler {
    pub hub: Hub,
    /// [`HEARTBEAT`] and [`LIFETIME`], unless a test is in a hurry.
    pub heartbeat: Duration,
    pub lifetime: Duration,
}

impl Handler {
    pub fn new(hub: Hub) -> Handler {
        Handler {
            hub,
            heartbeat: HEARTBEAT,
            lifetime: LIFETIME,
        }
    }
}

fn state(s: &str) -> pb::WorkState {
    match s {
        "untouched" => pb::WorkState::WORK_STATE_UNTOUCHED,
        "started" => pb::WorkState::WORK_STATE_STARTED,
        "solved" => pb::WorkState::WORK_STATE_SOLVED,
        _ => pb::WorkState::WORK_STATE_UNSPECIFIED,
    }
}

fn to_proto(e: Event) -> Says {
    let Event::Work(w) = e;
    let work = pb::Work {
        state: state(&w.state).into(),
        source: w.source,
        version: w.version,
        changed_at: w.changed_at.map(rpcx::time).into(),
        ..Default::default()
    };
    Says::from(pb::WorkChanged {
        exercise_id: w.exercise,
        work: work.into(),
        ..Default::default()
    })
}

fn says(event: Says) -> pb::WatchResponse {
    pb::WatchResponse {
        event: Some(event),
        ..Default::default()
    }
}

impl pb::LiveService for Handler {
    async fn watch(
        &self,
        ctx: RequestContext,
        _: ServiceRequest<'_, pb::WatchRequest>,
    ) -> ServiceResult<ServiceStream<impl Encodable<pb::WatchResponse> + Send + use<>>> {
        let watcher = self.hub.watch(&actor(&ctx)?).map_err(to_connect)?;
        let begun = Instant::now();
        let mut beat = interval_at(begun + self.heartbeat, self.heartbeat);
        beat.set_missed_tick_behavior(MissedTickBehavior::Delay);
        // Whoever leaves drops the stream, and with it the watcher.
        let page = (watcher, beat, begun + self.lifetime);
        let changes = stream::unfold(page, async |(mut watcher, mut beat, end)| {
            let event = tokio::select! {
                () = sleep_until(end) => return None,
                // None: it fell behind, or the service stops. The page comes again.
                change = watcher.next() => to_proto(change?),
                _ = beat.tick() => pb::LiveHeartbeat::default().into(),
            };
            Some((event, (watcher, beat, end)))
        });
        let ready = stream::iter([pb::LiveReady::default().into()]);
        let all = ready.chain(changes).map(|event| Ok(says(event)));
        // nginx (edgegate) would hold the events back.
        Ok(Response::stream(all).with_header("X-Accel-Buffering", "no"))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::body::{Body, BodyDataStream};
    use axum::http::{Request, header};
    use katalab_core::kernel::{Actor, Time, Uuid};
    use katalab_core::live::{MAX_WATCHERS, Work};
    use pb::LiveServiceExt;
    use tower::ServiceExt;

    use super::*;

    async fn watch(handler: Handler, actor: &Actor) -> axum::http::Response<Body> {
        let app = Arc::new(handler)
            .register(connectrpc::Router::new())
            .into_axum_router();
        let req = Request::post("/katalab.v1.LiveService/Watch")
            .header(header::CONTENT_TYPE, "application/connect+json")
            .extension(actor.clone())
            .body(Body::from("\0\0\0\0\x02{}"))
            .unwrap();
        app.oneshot(req).await.unwrap()
    }

    async fn next(body: &mut BodyDataStream) -> String {
        let message = body.next().await.expect("the end").unwrap();
        String::from_utf8(message[5..].to_vec()).unwrap()
    }

    #[tokio::test]
    async fn a_stream() {
        let hub = Hub::new(MAX_WATCHERS);
        let actor = Actor {
            id: Uuid::from_u128(1),
            ..Actor::default()
        };
        let res = watch(Handler::new(hub.clone()), &actor).await;
        assert_eq!(res.status(), 200);
        assert_eq!(res.headers()["x-accel-buffering"], "no");
        let mut body = res.into_body().into_data_stream();
        assert_eq!(next(&mut body).await, r#"{"ready":{}}"#);
        let work = Work {
            exercise: "rustlings/if1".into(),
            source: "fn main() {}".into(),
            version: 3,
            state: "solved".into(),
            changed_at: Some(Time::UNIX_EPOCH),
        };
        hub.publish(actor.id, Event::Work(work));
        let want = r#"{"work":{"exerciseId":"rustlings/if1","work":{"source":"fn main() {}","version":"3","state":"WORK_STATE_SOLVED","changedAt":"1970-01-01T00:00:00Z"}}}"#;
        assert_eq!(next(&mut body).await, want);
        drop(body);
        assert_eq!(hub.watching(actor.id), 0, "whoever left still counts");

        // The end is no error: the page comes again.
        let soon = Duration::from_millis(20);
        let brief = Handler {
            lifetime: soon,
            ..Handler::new(hub.clone())
        };
        let mut body = watch(brief, &actor).await.into_body().into_data_stream();
        next(&mut body).await;
        assert_eq!(next(&mut body).await, "{}", "its time is up");

        let quick = Handler {
            heartbeat: soon,
            ..Handler::new(hub.clone())
        };
        let mut body = watch(quick, &actor).await.into_body().into_data_stream();
        next(&mut body).await;
        for _ in 0..2 {
            assert_eq!(next(&mut body).await, r#"{"heartbeat":{}}"#);
        }
        hub.close();
        assert_eq!(next(&mut body).await, "{}", "the service stops");
    }
}

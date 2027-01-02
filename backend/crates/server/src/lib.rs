//! The service: adapters around the core, the Connect API and the web app.
//! [`app`] is the only place that knows every module and its adapters.

// Handlers implement the generated traits with plain `async fn`, which
// refines the trait's `impl Future` return type. That is intended.
#![allow(refining_impl_trait)]

pub mod account;
pub mod config;
pub mod course;
pub mod db;
mod guard;
mod hooks;
mod letters;
pub mod live;
pub mod mail;
mod news;
pub mod notification;
pub mod password;
pub mod practice;
pub mod report;
pub mod rpcx;
pub mod run;
pub mod seal;
pub mod site;
pub mod tutor;
pub mod webui;

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use connectrpc::{ConnectRpcService, Limits};
use idp_kit::channel::{Channel, Program};
use katalab_api::v1 as pb;
use katalab_core::account::{self as accounts, LineFrom, Roster, Subject};
use katalab_core::kernel::{Actor, Duration as Span, Result, Time, Uuid, fault};
use katalab_core::{course as courses, live as feeds, practice as practising, report as reports, run as running, tutor as tutors};
use sqlx::PgPool;
use tokio::sync::{SetOnce, watch};

use crate::config::Config;
use crate::seal::Sealer;

/// Bytes of one API request at most.
const MAX_REQUEST: usize = 1 << 20;
/// How often postgate is asked for answers to reports.
const ANSWERS_EVERY: Duration = Duration::from_secs(20);

/// Cut to microseconds, the precision PostgreSQL stores.
fn now() -> Time {
    let t = Time::now_utc();
    t - Span::nanoseconds(i64::from(t.nanosecond() % 1000))
}

/// Wires the accounts; the command line uses them alone.
pub async fn accounts(db: &PgPool) -> Result<accounts::Service> {
    let store = Arc::new(account::pg::Store(db.clone()));
    let secrets = Arc::new(password::Argon::default());
    Ok(accounts::Service::new(store, secrets, now, Uuid::now_v7).await)
}

/// Wires the mails (docu/mail.md). What there is to tell goes through `news`, which asks
/// people how they want it.
fn mails(cfg: &Config, db: &PgPool) -> Result<mail::Service> {
    let house = mail::house(&cfg.public_url)?;
    let mailer = match cfg.smtp_host.is_empty() {
        true => None,
        false => Some(Arc::new(mail::smtp::Sender::new(cfg, house)?) as _),
    };
    Ok(mail::Service {
        store: Arc::new(mail::pg::Store(db.clone())),
        mailer,
        settings: mail::Settings {
            configured: !cfg.smtp_host.is_empty(),
            host: cfg.smtp_host.clone(),
            from: cfg.mail_from.clone(),
        },
        test: letters::test(),
        now,
        new_id: Uuid::now_v7,
    })
}

/// Wires the operator's identity provider: a client that is configured by hand, or idp by
/// one line, which an admin can also paste later. It returns the latter.
async fn connect_idp(
    cfg: &Config,
    db: &PgPool,
    people: &mut accounts::Service,
    there: Arc<SetOnce<Arc<accounts::Service>>>,
) -> Result<Option<Arc<account::line::Line>>> {
    if !cfg.idp_issuer.is_empty() {
        people.line_from = LineFrom::Settings;
        let back = format!("{}/auth/idp/callback", cfg.public_url);
        let client =
            account::oidc::Client::new(&cfg.idp_issuer, &cfg.idp_id, &cfg.idp_secret, &back)?;
        people.idp = Some(Arc::new(client));
        return Ok(None);
    }
    let possible = !cfg.secret_key.is_empty() && account::line::usable(&cfg.public_url).is_ok();
    if cfg.idp_line.is_empty() && !possible {
        return Ok(None); // nobody asked for idp, so the service runs without
    }
    people.line_from = match cfg.idp_line.is_empty() {
        true => LineFrom::Page,
        false => LineFrom::Environment,
    };
    let sealed = Arc::new(Sealer::new(&cfg.secret_key)?);
    let settings = account::line::Settings {
        text: cfg.idp_line.clone(),
        public_url: cfg.public_url.clone(),
        version: cfg.version.clone(),
        label: cfg.idp_label.clone(),
    };
    let kept = |name| account::pg::StateStore::new(db.clone(), sealed.clone(), name);
    let stores = account::line::Stores {
        connection: kept("connection"),
        watch: kept("watch"),
    };
    let roster = Roster {
        store: people.store.clone(),
    };
    let gone = move |who: Subject| {
        let there = there.clone();
        Box::pin(async move { there.wait().await.gone(&who).await }) as _
    };
    let line = account::line::open(settings, stores, roster, Arc::new(gone)).await;
    let line = line.map_err(|e| {
        fault(format!(
            "the connection with idp, which KATALAB_SECRET_KEY seals: {e}"
        ))
    })?;
    people.line = Some(line.clone());
    Ok(Some(line))
}

/// All of the service, put together.
pub struct App {
    /// Serves the API, the probes and the web app, if there is one.
    pub router: Router,
    news: Arc<news::News>,
    inbox: Arc<reports::Service>,
    /// idp asks over it, as long as the service runs.
    _channel: Option<Channel>,
}

impl App {
    /// Does what nobody asks for, such as sending mails, until it shall `stop`. Then it
    /// ends after what is under way, 20 seconds later at most.
    pub fn work(&self, stop: watch::Receiver<bool>) -> impl Future<Output = ()> + use<> {
        let (news, inbox) = (self.news.clone(), self.inbox.clone());
        async move {
            tokio::join!(news.work(stop.clone()), answers(inbox, stop));
        }
    }
}

/// Fetches the answers to reports again and again, until it shall `stop`. What is under way
/// then is not waited for: the next one reads it again.
async fn answers(inbox: Arc<reports::Service>, mut stop: watch::Receiver<bool>) {
    if inbox.inbox.is_none() {
        return;
    }
    let again = async {
        loop {
            if let Err(e) = inbox.deliver().await {
                tracing::warn!(error = %e, "reading the answers to reports");
            }
            tokio::time::sleep(ANSWERS_EVERY).await;
        }
    };
    tokio::select! {
        () = again => {}
        _ = stop.wait_for(|stop| *stop) => {}
    }
}

/// Wires the runs: who checks them, and who is told.
fn runs(cfg: &Config, courses: hooks::Courses, practise: Arc<practising::Service>) -> Result<running::Service> {
    let mut runners: Vec<Arc<dyn running::Runner>> = Vec::new();
    for url in &cfg.runners {
        runners.push(Arc::new(run::runner::Runner::new(url, &cfg.runner_token)?));
    }
    let catalogue = Arc::new(katalab_content::catalogue::run::embedded());
    let recorder = Arc::new(hooks::Recorder { courses, practise });
    let mut service = running::Service::new(catalogue, recorder, runners, now);
    service.harness = Some(Arc::new(running::harness::Writer));
    // The marker of a harness's lines: random, not from the clock.
    service.nonce = Arc::new(|| Uuid::new_v4().simple().to_string());
    Ok(service)
}

/// Wires the tutor. Without a secret key it offers nothing.
fn tutor(
    cfg: &Config,
    db: &PgPool,
    catalogue: &Arc<dyn courses::Catalogue>,
    checks: Arc<running::Service>,
) -> Result<tutors::Service> {
    let mut service = tutors::Service::new(
        Arc::new(tutor::pg::Store(db.clone())),
        Arc::new(hooks::Exercises(catalogue.clone())),
        Arc::new(tutor::provider::Client::new()?),
        now,
        Uuid::now_v7,
    );
    service.checker = Some(checks);
    service.allowed = cfg.tutor_urls.clone();
    if !cfg.secret_key.is_empty() {
        service.sealer = Some(Arc::new(Sealer::new(&cfg.secret_key)?));
    }
    Ok(service)
}

/// Tells the others what the tutor did, and the tutor how far somebody is.
fn tell_the_tutor(
    mut ask: tutors::Service,
    news: &Arc<news::News>,
    courses: hooks::Courses,
    practise: &Arc<practising::Service>,
) -> tutors::Service {
    let coach = practise.clone();
    ask.coach = Some(Arc::new(move |actor: Actor| {
        let coach = coach.clone();
        Box::pin(async move { coach.coach(&actor).await })
    }));
    ask.news = Some(news.clone());
    // A review that covers every must-have completes a design task; where the tutor cannot
    // review, the learner's own tick does (spec 010).
    let map = practise.clone();
    ask.reviewed = Some(Arc::new(move |actor: Actor, exercise: String| {
        let (map, courses) = (map.clone(), courses.clone());
        Box::pin(async move {
            if let Err(e) = map.ran(&actor, &exercise, true).await {
                tracing::error!(error = %e, "noting a review for the concept map");
            }
            courses.solved(&actor, &exercise).await
        })
    }));
    let map = practise.clone();
    ask.counted = Some(Arc::new(move |actor: Actor, exercise: String| {
        let map = map.clone();
        Box::pin(async move {
            if exercise == tutors::FOR_YOU {
                return;
            }
            if let Err(e) = map.asked(&actor, &exercise).await {
                tracing::error!(error = %e, "noting a question for the concept map");
            }
        })
    }));
    ask
}

/// Puts the service together. When it is `stopping`, the streams that stay open as long as a
/// page does end too, so that the service need not wait for them.
pub async fn app(
    cfg: &Config,
    db: PgPool,
    web: Option<webui::Files>,
    stopping: watch::Receiver<bool>,
) -> Result<App> {
    let mut people = accounts(&db).await?;
    people.options = accounts::Options {
        registration: cfg.registration,
        guests: cfg.guests,
        url: cfg.public_url.clone(),
        idp_name: cfg.idp_label.clone(),
    };
    let mails = Arc::new(mails(cfg, &db)?);
    if mails.mailer.is_some() {
        people.mailer = Some(Arc::new(letters::Letters(mails.clone())));
    }
    let notifications = Arc::new(notification::Service {
        store: Arc::new(notification::pg::Store(db.clone())),
        now,
        new_id: Uuid::now_v7,
    });
    let there = Arc::new(SetOnce::new());
    let news = Arc::new(news::News::new(there.clone(), notifications.clone(), mails.clone()));
    people.news = Some(news.clone());
    if !cfg.google_id.is_empty() {
        let issuer = match cfg.google_issuer.as_str() {
            "" => account::google::ISSUER,
            own => own,
        };
        let back = format!("{}/auth/google/callback", cfg.public_url);
        let client =
            account::google::Client::new(issuer, &cfg.google_id, &cfg.google_secret, &back)?;
        people.google = Some(Arc::new(client));
    }
    let idp = connect_idp(cfg, &db, &mut people, there.clone()).await?;
    let people = Arc::new(people);
    let _ = there.set(people.clone());
    let (imprint, privacy) = site::legal(&cfg.legal_dir)?;

    let hub = feeds::Hub::new(feeds::MAX_WATCHERS);
    let (closing, mut stop) = (hub.clone(), stopping.clone());
    tokio::spawn(async move {
        let _ = stop.wait_for(|stop| *stop).await;
        closing.close();
    });

    let kept: Arc<dyn courses::Store> = Arc::new(course::pg::Store(db.clone()));
    let practise = Arc::new(practising::Service::new(
        Arc::new(practice::pg::Store(db.clone())),
        Arc::new(katalab_content::catalogue::practice::embedded()),
        Arc::new(hooks::Progress(kept.clone())),
        now,
    ));
    let late = hooks::Courses::default();
    let checks = Arc::new(runs(cfg, late.clone(), practise.clone())?);
    let catalogue: Arc<dyn courses::Catalogue> =
        Arc::new(katalab_content::catalogue::course::embedded());
    let ask = tutor(cfg, &db, &catalogue, checks.clone())?;
    let ask = Arc::new(tell_the_tutor(ask, &news, late.clone(), &practise));

    let mut courses = courses::Service::new(kept, catalogue, now);
    courses.announcer = Some(Arc::new(hooks::Announcer(hub.clone())));
    let noted = practise.clone();
    // A lesson or design task done counts on the map like a passed run.
    courses.completed = Some(Arc::new(move |actor: Actor, id: String| {
        let noted = noted.clone();
        Box::pin(async move {
            if let Err(e) = noted.ran(&actor, &id, true).await {
                tracing::error!(error = %e, "noting a completion for the concept map");
            }
        })
    }));
    let languages = checks.clone();
    courses.languages = Some(Arc::new(move || {
        let languages = languages.clone();
        Box::pin(async move { languages.languages().await })
    }));
    let reviewer = ask.clone();
    courses.can_review = Some(Arc::new(move |actor: Actor| {
        let reviewer = reviewer.clone();
        Box::pin(async move { reviewer.can_review(&actor).await })
    }));
    let courses = Arc::new(courses);
    let _ = late.0.set(courses.clone());

    let mut inbox = reports::Service::new(
        Arc::new(report::pg::Store(db.clone())),
        news.clone(),
        now,
    );
    if !cfg.postgate_url.is_empty() {
        let client =
            report::postgate::Client::new(&cfg.postgate_url, &cfg.postgate_key, &cfg.version)?;
        inbox.inbox = Some(Arc::new(client));
    }
    let inbox = Arc::new(inbox);

    let (offering, offers) = (ask.clone(), people.clone());
    let about = site::Handler {
        site: pb::GetSiteResponse {
            guests: cfg.guests,
            registration: cfg.registration,
            google: people.google.is_some(),
            mail: people.mailer.is_some(),
            imprint,
            privacy,
            reports: inbox.inbox.is_some(),
            ..Default::default()
        },
        tutor: Arc::new(move || {
            let offering = offering.clone();
            Box::pin(async move { offering.available().await })
        }),
        idp: Arc::new(move || offers.offers()),
    };
    let accounts = Arc::new(account::rpc::Handler {
        service: people.clone(),
        cookie_secure: cfg.cookie_secure,
        trust_proxy: cfg.trust_proxy,
    });
    let trust_proxy = cfg.trust_proxy;

    let channel = idp.map(|line| {
        let people = people.clone();
        let settings = notification::idp::Settings {
            service: notifications.clone(),
            offer: news.offer(),
            who: Arc::new(move |sub: String| {
                let people = people.clone();
                Box::pin(async move { people.asked_for(&sub).await })
            }),
            page: "/account/notifications".into(),
        };
        let program = Program::default().notifications(settings);
        Channel::keep(line.idp(), program, Arc::new(account::line::log))
    });

    let rpc = connectrpc::Router::new();
    let rpc = pb::SiteServiceExt::register(Arc::new(about), rpc);
    let rpc = pb::AccountServiceExt::register(accounts.clone(), rpc);
    let handler = course::rpc::Handler { service: courses };
    let rpc = pb::CourseServiceExt::register(Arc::new(handler), rpc);
    let handler = run::rpc::Handler {
        service: checks,
        trust_proxy,
    };
    let rpc = pb::RunServiceExt::register(Arc::new(handler), rpc);
    let rpc = pb::LiveServiceExt::register(Arc::new(live::rpc::Handler::new(hub)), rpc);
    let handler = practice::rpc::Handler { service: practise };
    let rpc = pb::PracticeServiceExt::register(Arc::new(handler), rpc);
    let handler = tutor::rpc::Handler {
        service: ask.clone(),
        trust_proxy,
    };
    let rpc = pb::TutorServiceExt::register(Arc::new(handler), rpc);
    let handler = tutor::rpc::Admin { service: ask };
    let rpc = pb::TutorAdminServiceExt::register(Arc::new(handler), rpc);
    let handler = report::rpc::Handler {
        service: inbox.clone(),
        trust_proxy,
    };
    let rpc = pb::ReportServiceExt::register(Arc::new(handler), rpc);
    let handler = mail::rpc::Handler { service: mails };
    let rpc = pb::MailServiceExt::register(Arc::new(handler), rpc);
    let handler = notification::rpc::Handler {
        service: notifications,
        offer: news.offer(),
    };
    let rpc = pb::NotificationServiceExt::register(Arc::new(handler), rpc);
    let rpc = ConnectRpcService::new(rpc)
        .with_limits(
            Limits::default()
                .with_max_request_body_size(MAX_REQUEST)
                .with_max_message_size(MAX_REQUEST),
        )
        .with_interceptor(account::rpc::Authorize(accounts.clone()));

    let mut router = Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/readyz", get(ready))
        .with_state(db)
        .merge(accounts.google_routes())
        .merge(accounts.idp_routes());
    for name in SERVICES {
        router = router.route_service(&format!("/katalab.v1.{name}/{{method}}"), rpc.clone());
    }
    if let Some(files) = web {
        router = router.fallback(move |method: Method, uri: Uri, headers: HeaderMap| async move {
            webui::serve(files, &method, &uri, &headers)
        });
    }
    let router = router
        .layer(middleware::from_fn(guard::own_pages_only))
        .layer(middleware::from_fn(headers));
    Ok(App {
        router,
        news,
        inbox,
        _channel: channel,
    })
}

/// Those of proto/katalab/v1. A call to any other is no call.
const SERVICES: [&str; 11] = [
    "AccountService",
    "CourseService",
    "LiveService",
    "MailService",
    "NotificationService",
    "PracticeService",
    "ReportService",
    "RunService",
    "SiteService",
    "TutorAdminService",
    "TutorService",
];

async fn ready(State(db): State<PgPool>) -> Response {
    let ping = sqlx::query("SELECT 1").execute(&db);
    match tokio::time::timeout(Duration::from_secs(1), ping).await {
        Ok(Ok(_)) => "ok".into_response(),
        _ => (StatusCode::SERVICE_UNAVAILABLE, "database unavailable\n").into_response(),
    }
}

/// Every answer carries them.
async fn headers(req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    let all = res.headers_mut();
    let fixed = HeaderValue::from_static;
    all.insert(header::X_CONTENT_TYPE_OPTIONS, fixed("nosniff"));
    all.insert(header::X_FRAME_OPTIONS, fixed("DENY"));
    all.insert(header::REFERRER_POLICY, fixed("same-origin"));
    res
}

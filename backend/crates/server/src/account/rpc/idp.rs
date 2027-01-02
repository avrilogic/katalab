//! Two ways lead to the operator's identity provider and back over the same addresses: with
//! a client that is configured by hand, whose attempt is in a cookie (spec 014), and over a
//! connection by a line (way.rs, spec 015).

use std::sync::Arc;

use axum::Router;
use axum::extract::State;
use axum::http::HeaderValue;
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use katalab_core::account::{ATTEMPT_LENGTH, Account, Answer, PROOF_LENGTH, Why};
use katalab_core::kernel::{Error, Kind, Result};

use super::Handler;
use super::google::{Kept, asked, go, own_path, reason};
use super::session::{COOKIE_NAME, cookie_of};
use crate::rpcx::whole;

/// Holds one try at the identity provider while the browser is there.
const IDP_COOKIE: &str = "katalab_idp";

/// The browser's half of the proof that connects an account; the other half is the code in
/// the mail.
pub(super) const IDP_PROOF_COOKIE: &str = "katalab_idp_code";

impl Handler {
    /// The addresses of the operator's identity provider: to sign in, to connect the
    /// account that is signed in, and where both come back.
    pub fn idp_routes(self: &Arc<Self>) -> Router {
        Router::new()
            .route("/auth/idp/start", get(start))
            .route("/auth/idp/connect", get(connect))
            .route("/auth/idp/callback", get(callback))
            .with_state(self.clone())
    }

    /// The account of the browser that opens a plain address.
    async fn signed_in(&self, req: &Parts) -> Result<Account> {
        let token = cookie_of(&req.headers, COOKIE_NAME);
        Ok(self.service.authenticate(token).await?.account)
    }

    async fn begin_idp(&self, page: &str, kept: Kept) -> Response {
        let begun = self.service.begin_idp(!kept.account.is_empty()).await;
        let begun = begun.and_then(|(to, at)| {
            let cookie = self.keep_attempt(IDP_COOKIE, at, kept, ATTEMPT_LENGTH)?;
            Ok((to, cookie))
        });
        match begun {
            Ok((to, cookie)) => go(&to, [cookie]),
            Err(e) => idp_problem(page, &e, None),
        }
    }

    async fn finish_idp(&self, req: &Parts) -> Response {
        let (kept, taken) = self.take_attempt(&req.headers, IDP_COOKIE);
        let answer = Answer {
            state: asked(req, "state"),
            code: asked(req, "code"),
            issuer: asked(req, "iss"),
            error: asked(req, "error"),
        };
        if !kept.account.is_empty() {
            return match self.connect_idp(req, &kept, answer).await {
                Ok(proof) => {
                    let proof = self.cookie(IDP_PROOF_COOKIE, &proof, PROOF_LENGTH);
                    go("/idp", [taken, proof])
                }
                Err(e) => idp_problem("/account", &e, Some(taken)),
            };
        }
        let (service, at) = (self.service.clone(), kept.attempt());
        match whole(async move { service.finish_idp(&at, &answer).await }).await {
            Ok(session) => go(own_path(&kept.next), [taken, self.session_cookie(&session)]),
            Err(e) => idp_problem("/login", &e, Some(taken)),
        }
    }

    async fn connect_idp(&self, req: &Parts, kept: &Kept, answer: Answer) -> Result<String> {
        let a = self.signed_in(req).await?;
        if a.id.to_string() != kept.account {
            return Err(Why::Interrupted.refusal()); // somebody else has signed in meanwhile
        }
        let (service, at, client) = (self.service.clone(), kept.attempt(), self.client_of(req));
        whole(async move { service.connect_idp(&a, &at, &answer, &client).await }).await
    }
}

async fn start(State(h): State<Arc<Handler>>, req: Parts) -> Response {
    if h.service.line.is_some() {
        return h.start_way(&req).await;
    }
    let kept = Kept {
        next: asked(&req, "next"),
        ..Default::default()
    };
    h.begin_idp("/login", kept).await
}

async fn connect(State(h): State<Arc<Handler>>, req: Parts) -> Response {
    let a = match h.signed_in(&req).await {
        Ok(a) => a,
        Err(e) => return idp_problem("/account", &e, None),
    };
    let kept = Kept {
        account: a.id.to_string(),
        ..Default::default()
    };
    h.begin_idp("/account", kept).await
}

async fn callback(State(h): State<Arc<Handler>>, req: Parts) -> Response {
    match h.service.line {
        Some(_) => h.arrive(&req).await,
        None => h.finish_idp(&req).await,
    }
}

/// The code of what went wrong, as with Google; the words are in webui/src/lib/idp.ts.
fn idp_code(e: &Error) -> &'static str {
    match e.cause() {
        Some(Why::NoIdp) => "idp_off",
        Some(Why::Interrupted) => "idp_interrupted",
        Some(Why::IdpRefused) => "idp_refused",
        Some(Why::IdpUnknown) => "idp_unknown",
        Some(Why::IdpTaken) => "idp_taken",
        Some(Why::IdpConnected) => "idp_connected",
        Some(Why::NoMail) => "idp_no_mail",
        Some(Why::ManyMails) => "idp_many_mails",
        Some(Why::MailFailed(_)) => "idp_mail_failed",
        Some(Why::IdpSaysNo) => "idp_not_allowed",
        _ if e.is(Kind::Unavailable) => "idp_offline",
        _ => "idp_failed",
    }
}

/// Sends the browser to a page that says what went wrong; who has to sign in first gets
/// there over the sign-in page.
pub(super) fn idp_problem(page: &str, e: &Error, cookie: Option<HeaderValue>) -> Response {
    tracing::warn!(error = %e, cause = reason(e), "identity provider");
    go(&format!("{page}?problem={}", idp_code(e)), cookie)
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::{Request, header};
    use katalab_core::account::{Attempt, Idp, Subject};
    use katalab_core::kernel::{async_trait, fault, refusal};
    use tower::ServiceExt;

    use super::super::tests::{handler, service};
    use super::*;

    struct Gone;

    #[async_trait]
    impl Idp for Gone {
        async fn begin(&self, _: bool) -> Result<(String, Attempt)> {
            Err(refusal(Kind::Unavailable, "nobody answers"))
        }

        async fn finish(&self, _: &Attempt, _: &Answer) -> Result<Subject> {
            Err(refusal(Kind::Unavailable, "nobody answers"))
        }
    }

    /// A provider that is not there leads back to the sign-in page, which says so.
    #[tokio::test]
    async fn out_of_reach() {
        for (idp, want) in [
            (Some(Arc::new(Gone) as Arc<dyn Idp>), "idp_offline"),
            (None, "idp_off"),
        ] {
            let mut service = service().await;
            service.idp = idp;
            let asks = Request::get("/auth/idp/start?next=/rustlings").body(Body::empty());
            let res = handler(service).routes().oneshot(asks.unwrap()).await;
            let res = res.unwrap();
            assert_eq!(res.status(), 303);
            let want = format!("/login?problem={want}");
            assert_eq!(res.headers()[header::LOCATION], want);
        }
    }

    #[test]
    fn an_idp_problem_answers_with_a_code() {
        let no_route = || std::io::Error::other("no route");
        for (e, want) in [
            (Why::NoIdp.refusal(), "idp_off"),
            (Why::Interrupted.refusal(), "idp_interrupted"),
            (Why::IdpRefused.refusal(), "idp_refused"),
            (Why::IdpUnknown.refusal(), "idp_unknown"),
            (Why::IdpTaken.refusal(), "idp_taken"),
            (Why::IdpConnected.refusal(), "idp_connected"),
            (Why::NoMail.refusal(), "idp_no_mail"),
            (Why::ManyMails.refusal(), "idp_many_mails"),
            (
                Why::MailFailed("no route".into()).refusal(),
                "idp_mail_failed",
            ),
            (
                refusal(Kind::Unavailable, "x").because(no_route()),
                "idp_offline",
            ),
            (fault("x"), "idp_failed"),
        ] {
            assert_eq!(idp_code(&e), want, "{e}");
        }
    }
}

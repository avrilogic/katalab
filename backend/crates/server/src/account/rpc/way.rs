//! To idp and back over a connection by a line, and how that connection stands.

use axum::http::request::Parts;
use axum::http::{HeaderValue, header};
use axum::response::Response;
use katalab_api::v1 as pb;
use katalab_core::account::{
    Arrival, Connection, ConnectionState, LineFrom, Opening, Problem, Trouble, Wish,
};
use url::form_urlencoded::Serializer;

use super::Handler;
use super::google::{asked, go, own_path};
use super::idp::idp_problem;
use super::session::{COOKIE_NAME, cookie_of};
use crate::rpcx::whole;

impl Handler {
    /// Sends the browser to idp, to sign in or for a new account.
    pub(super) async fn start_way(&self, req: &Parts) -> Response {
        let sign_up = !asked(req, "signup").is_empty();
        let (next, client) = (asked(req, "next"), self.client_of(req));
        let begun = self.service.begin_way(sign_up, own_path(&next), &client);
        match begun.await {
            Ok((to, token)) => go(&to, [self.way_cookie(&token)]),
            Err(e) if sign_up => idp_problem("/register", &e, None),
            Err(e) => idp_problem("/login", &e, None),
        }
    }

    /// Takes the browser in that comes back from idp.
    pub(super) async fn arrive(&self, req: &Parts) -> Response {
        let (service, way) = (self.service.clone(), self.way_of(&req.headers).to_owned());
        let session = cookie_of(&req.headers, COOKIE_NAME).to_owned();
        let answer = req.uri.query().unwrap_or_default().to_owned();
        let signed_in = !session.is_empty();
        let arrived = whole(async move { Ok(service.arrive(&way, &session, &answer).await) });
        let (end, done) = match arrived.await {
            Ok(arrived) => arrived,
            Err(e) => (Arrival::default(), Err(e)),
        };
        let problem = match done {
            Ok(()) => end.problem.map(Problem::as_str),
            Err(e) => {
                tracing::error!(error = %e, "coming back from idp");
                Some("failed")
            }
        };
        // Good for one return, whatever came of it; whoever is asked something now gets a
        // new one.
        let asks = match end.newcomer.is_empty() {
            true => &end.take_back,
            false => &end.newcomer,
        };
        let session = (!end.session.is_empty()).then(|| self.session_cookie(&end.session));
        let cookies = [Some(self.way_cookie(asks)), session];
        let mut res = go(
            &page(&end, problem, signed_in),
            cookies.into_iter().flatten(),
        );
        let no_store = HeaderValue::from_static("no-store");
        res.headers_mut().insert(header::CACHE_CONTROL, no_store);
        res
    }
}

/// Where somebody goes who came back, and was `signed_in` here when they went.
fn page(end: &Arrival, problem: Option<&str>, signed_in: bool) -> String {
    let Some(problem) = problem else {
        return match (end.newcomer.is_empty(), end.take_back.is_empty()) {
            (false, _) => "/welcome".to_owned(),
            (_, false) => "/account/take-back".to_owned(),
            _ => end.next.clone(),
        };
    };
    let mut q = Serializer::new(String::new());
    let page = match end.wish {
        Some(Wish::SignUp) => "/register",
        Some(Wish::SignIn) => {
            if !matches!(end.next.as_str(), "" | "/") {
                q.append_pair("next", &end.next);
            }
            "/login"
        }
        // Nobody knows what they wanted. Without a session it can only be to get in.
        None if !signed_in => "/login",
        _ => "/account",
    };
    q.append_pair("problem", &format!("idp_{problem}"));
    format!("{page}?{}", q.finish())
}

pub(super) fn to_opening(o: Opening) -> pb::Opening {
    match o {
        Opening::Allowed => pb::Opening::OPENING_ALLOWED,
        Opening::Taken => pb::Opening::OPENING_TAKEN,
        Opening::NoAddress => pb::Opening::OPENING_NO_ADDRESS,
        Opening::Closed => pb::Opening::OPENING_CLOSED,
    }
}

pub(super) fn to_line_from(from: LineFrom) -> pb::LineFrom {
    match from {
        LineFrom::Nowhere => pb::LineFrom::LINE_FROM_NOWHERE,
        LineFrom::Page => pb::LineFrom::LINE_FROM_PAGE,
        LineFrom::Environment => pb::LineFrom::LINE_FROM_ENVIRONMENT,
        LineFrom::Settings => pb::LineFrom::LINE_FROM_SETTINGS,
    }
}

fn to_state(s: ConnectionState) -> pb::ConnectionState {
    match s {
        ConnectionState::Off => pb::ConnectionState::CONNECTION_STATE_OFF,
        ConnectionState::Trying => pb::ConnectionState::CONNECTION_STATE_TRYING,
        ConnectionState::Asking => pb::ConnectionState::CONNECTION_STATE_ASKING,
        ConnectionState::Made => pb::ConnectionState::CONNECTION_STATE_CONNECTED,
        ConnectionState::Broken => pb::ConnectionState::CONNECTION_STATE_BROKEN,
    }
}

fn to_trouble(t: Trouble) -> pb::ConnectionTrouble {
    match t {
        Trouble::Refused => pb::ConnectionTrouble::CONNECTION_TROUBLE_REFUSED,
        Trouble::Declined => pb::ConnectionTrouble::CONNECTION_TROUBLE_DECLINED,
        Trouble::OtherHost => pb::ConnectionTrouble::CONNECTION_TROUBLE_OTHER_HOST,
        Trouble::NotIdp => pb::ConnectionTrouble::CONNECTION_TROUBLE_NOT_IDP,
        Trouble::NotTaken => pb::ConnectionTrouble::CONNECTION_TROUBLE_NOT_TAKEN,
        Trouble::Elsewhere => pb::ConnectionTrouble::CONNECTION_TROUBLE_ELSEWHERE,
        Trouble::Unknown => pb::ConnectionTrouble::CONNECTION_TROUBLE_UNKNOWN,
    }
}

pub(super) fn to_connection(c: Connection) -> pb::Connection {
    pb::Connection {
        state: to_state(c.state).into(),
        name: c.name,
        code: c.code,
        link: c.link,
        trouble: c.trouble.map(to_trouble).unwrap_or_default().into(),
        reason: c.reason,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn where_it_goes_on() {
        let token = || "t".to_owned();
        let end = |wish, next: &str| Arrival {
            wish: Some(wish),
            next: next.into(),
            ..Default::default()
        };
        let asked = Arrival {
            newcomer: token(),
            ..end(Wish::SignIn, "/a")
        };
        let takes = Arrival {
            take_back: token(),
            ..end(Wish::TakeBack, "/account")
        };
        for (end, problem, want) in [
            (end(Wish::SignIn, "/a?b"), None, "/a?b"),
            (asked, None, "/welcome"),
            (takes, None, "/account/take-back"),
            (
                end(Wish::SignIn, "/a?b"),
                Some("taken"),
                "/login?next=%2Fa%3Fb&problem=idp_taken",
            ),
            (
                end(Wish::SignIn, "/"),
                Some("failed"),
                "/login?problem=idp_failed",
            ),
            (
                end(Wish::SignUp, "/a"),
                Some("cancelled"),
                "/register?problem=idp_cancelled",
            ),
            (
                end(Wish::Link, "/account?done=connected"),
                Some("connected"),
                "/account?problem=idp_connected",
            ),
        ] {
            assert_eq!(page(&end, problem, false), want);
        }
        // The database was away, so nobody knows with what they went.
        let lost = |signed_in| page(&Arrival::default(), Some("failed"), signed_in);
        assert_eq!(lost(false), "/login?problem=idp_failed");
        assert_eq!(lost(true), "/account?problem=idp_failed");
    }
}

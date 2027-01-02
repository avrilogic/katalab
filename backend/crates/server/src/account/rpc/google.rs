//! Signing in with Google: two addresses that a browser opens, and therefore plain HTTP.
//! Also what they share with the ones of the operator's identity provider.

use std::sync::Arc;

use axum::Router;
use axum::extract::State;
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, header};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use connectrpc::PeerAddr;
use katalab_core::account::{Attempt, PROOF_LENGTH, Why};
use katalab_core::kernel::{Duration, Error, Kind};
use serde::{Deserialize, Serialize};
use url::form_urlencoded;

use super::Handler;
use super::session::cookie_of;
use crate::rpcx::{address_of, household, whole};

/// Holds one try to sign in with Google while the browser is there. Only the two handlers
/// below read it.
const ATTEMPT_COOKIE: &str = "katalab_google";

/// The browser's half of the proof that an address belongs to a Google account; the other
/// half is the code in the mail.
pub(super) const PROOF_COOKIE: &str = "katalab_google_code";

/// A try as the browser keeps it while it is away.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub(super) struct Kept {
    pub state: String,
    pub nonce: String,
    pub verifier: String,
    pub next: String,
    /// Who wants to connect their account; empty to sign in.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub account: String,
}

impl Kept {
    pub fn attempt(&self) -> Attempt {
        Attempt {
            state: self.state.clone(),
            nonce: self.nonce.clone(),
            verifier: self.verifier.clone(),
        }
    }

    fn read(cookie: &str) -> Option<Kept> {
        let raw = BASE64_URL_SAFE_NO_PAD.decode(cookie).ok()?;
        serde_json::from_slice(&raw).ok()
    }

    fn write(&self) -> Result<String, Error> {
        Ok(BASE64_URL_SAFE_NO_PAD.encode(serde_json::to_vec(self)?))
    }
}

impl Handler {
    /// The addresses of signing in with a provider: [`Handler::google_routes`] and
    /// [`Handler::idp_routes`].
    pub fn routes(self: &Arc<Self>) -> Router {
        self.google_routes().merge(self.idp_routes())
    }

    /// The two addresses of signing in with Google.
    pub fn google_routes(self: &Arc<Self>) -> Router {
        Router::new()
            .route("/auth/google/start", get(start))
            .route("/auth/google/callback", get(finish))
            .with_state(self.clone())
    }

    /// The cookie that gives the browser a try to keep.
    pub(super) fn keep_attempt(
        &self,
        cookie: &str,
        at: Attempt,
        kept: Kept,
        length: Duration,
    ) -> Result<HeaderValue, Error> {
        let kept = Kept {
            state: at.state,
            nonce: at.nonce,
            verifier: at.verifier,
            ..kept
        };
        Ok(self.cookie(cookie, &kept.write()?, length))
    }

    /// The try the browser has kept, and the cookie that takes it away. Without one it is
    /// empty, which every provider refuses.
    pub(super) fn take_attempt(&self, headers: &HeaderMap, cookie: &str) -> (Kept, HeaderValue) {
        let kept = Kept::read(cookie_of(headers, cookie)).unwrap_or_default();
        (kept, self.cookie(cookie, "", Duration::ZERO))
    }

    /// Where a browser is in the network that opens a plain address, for limits.
    pub(super) fn client_of(&self, req: &Parts) -> String {
        let peer = req.extensions.get::<PeerAddr>().map(|p| p.0);
        household(&address_of(peer, &req.headers, self.trust_proxy))
    }
}

/// A value of the query, empty if there is none.
pub(super) fn asked(req: &Parts, name: &str) -> String {
    let query = req.uri.query().unwrap_or_default();
    let mut pairs = form_urlencoded::parse(query.as_bytes());
    let found = pairs.find(|(k, _)| k == name);
    found.map(|(_, v)| v.into_owned()).unwrap_or_default()
}

/// Sends the browser on, with these cookies.
pub(super) fn go(to: &str, cookies: impl IntoIterator<Item = HeaderValue>) -> Response {
    let mut res = Redirect::to(&location(to)).into_response();
    for cookie in cookies {
        res.headers_mut().append(header::SET_COOKIE, cookie);
    }
    res
}

/// An address as it stands in the header: a path of this site without detours, and
/// nothing beyond ASCII.
fn location(to: &str) -> String {
    let mut clean = String::with_capacity(to.len());
    if to.starts_with('/') {
        let (path, query) = to.split_at(to.find('?').unwrap_or(to.len()));
        let mut parts = Vec::new();
        for part in path.split('/') {
            match part {
                "" | "." => {}
                ".." => drop(parts.pop()),
                part => parts.push(part),
            }
        }
        for part in &parts {
            clean.push('/');
            clean.push_str(part);
        }
        if parts.is_empty() || path.ends_with('/') {
            clean.push('/');
        }
        clean.push_str(query);
    } else {
        clean.push_str(to);
    }
    let mut out = String::with_capacity(clean.len());
    for b in clean.bytes() {
        match b.is_ascii() {
            true => out.push(char::from(b)),
            false => out.push_str(&format!("%{b:02x}")),
        }
    }
    out
}

/// Keeps the browser on this site.
pub(super) fn own_path(next: &str) -> &str {
    let (address, fragment) = next.split_once('#').unwrap_or((next, ""));
    let path = address.split('?').next().unwrap_or_default();
    let strange = next.contains(|c: char| c.is_ascii_control() || c == '\\');
    if strange
        || !next.starts_with('/')
        || next.starts_with("//")
        || !well_escaped(path)
        || !well_escaped(fragment)
    {
        return "/";
    }
    next
}

/// Two hexadecimal digits follow every %.
fn well_escaped(s: &str) -> bool {
    s.split('%').skip(1).all(|after| {
        let digits = after.as_bytes().get(..2);
        digits.is_some_and(|d| d.iter().all(u8::is_ascii_hexdigit))
    })
}

async fn start(State(h): State<Arc<Handler>>, req: Parts) -> Response {
    let begun = h.service.begin_google().await.and_then(|(to, at)| {
        let kept = Kept {
            next: asked(&req, "next"),
            ..Default::default()
        };
        let cookie = h.keep_attempt(ATTEMPT_COOKIE, at, kept, Duration::minutes(10))?;
        Ok((to, cookie))
    });
    match begun {
        Ok((to, cookie)) => go(&to, [cookie]),
        Err(e) => problem(&e, None),
    }
}

async fn finish(State(h): State<Arc<Handler>>, req: Parts) -> Response {
    let (kept, taken) = h.take_attempt(&req.headers, ATTEMPT_COOKIE);
    if !asked(&req, "error").is_empty() {
        return go("/login", [taken]); // broken off at Google
    }
    let (service, client) = (h.service.clone(), h.client_of(&req));
    let (at, state, code) = (kept.attempt(), asked(&req, "state"), asked(&req, "code"));
    let done = whole(async move { service.finish_google(&at, &state, &code, &client).await });
    let next = own_path(&kept.next);
    match done.await {
        Err(e) => problem(&e, Some(taken)),
        Ok((_, proof)) if !proof.is_empty() => {
            let next: String = form_urlencoded::byte_serialize(next.as_bytes()).collect();
            let proof = h.cookie(PROOF_COOKIE, &proof, PROOF_LENGTH);
            go(&format!("/google?next={next}"), [taken, proof])
        }
        Ok((session, _)) => go(next, [taken, h.session_cookie(&session)]),
    }
}

/// The code of what went wrong. The page has the words for it (webui/src/lib/google.ts): a
/// text in the address would let every link put its own words on the sign-in page.
fn code(e: &Error) -> &'static str {
    match e.cause() {
        Some(Why::NoGoogle) => "google_off",
        Some(Why::Interrupted) => "google_interrupted",
        Some(Why::Unconfirmed) => "google_unconfirmed",
        Some(Why::BadAddress) => "google_bad_address",
        Some(Why::OtherGoogle) => "google_other",
        Some(Why::GoogleTaken) => "google_taken",
        Some(Why::Closed) => "google_closed",
        Some(Why::KeptByIdp) => "google_kept",
        Some(Why::IdpSaysNo) => "google_idp_says_no",
        Some(Why::NoMail) => "google_no_mail",
        Some(Why::ManyMails) => "google_many_mails",
        Some(Why::MailFailed(_)) => "google_mail_failed",
        _ if e.is(Kind::Unavailable) => "google_offline",
        _ if e.is(Kind::Exists) => "google_exists",
        _ => "google_failed",
    }
}

/// Sends the browser to the sign-in page, which says what went wrong.
fn problem(e: &Error, cookie: Option<HeaderValue>) -> Response {
    tracing::warn!(error = %e, cause = reason(e), "google sign-in");
    go(&format!("/login?problem={}", code(e)), cookie)
}

/// What a refusal does not say itself, for the log.
pub(super) fn reason(e: &Error) -> String {
    match e {
        Error::Refusal { cause: Some(c), .. } => c.to_string(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use katalab_core::kernel::{fault, refusal};

    use super::*;

    /// What went wrong goes to the sign-in page as a code, never as a text.
    #[test]
    fn a_problem_answers_with_a_code() {
        let no_route = || std::io::Error::other("no route");
        for (e, want) in [
            (Why::NoGoogle.refusal(), "google_off"),
            (Why::Interrupted.refusal(), "google_interrupted"),
            (Why::Unconfirmed.refusal(), "google_unconfirmed"),
            (Why::BadAddress.refusal(), "google_bad_address"),
            (Why::OtherGoogle.refusal(), "google_other"),
            (Why::GoogleTaken.refusal(), "google_taken"),
            (Why::Closed.refusal(), "google_closed"),
            (Why::NoMail.refusal(), "google_no_mail"),
            (Why::ManyMails.refusal(), "google_many_mails"),
            (
                Why::MailFailed("no route".into()).refusal(),
                "google_mail_failed",
            ),
            (
                refusal(Kind::Unavailable, "x").because(no_route()),
                "google_offline",
            ),
            (refusal(Kind::Exists, "x"), "google_exists"),
            (
                refusal(Kind::Forbidden, "a refusal nobody gave a code"),
                "google_failed",
            ),
            (fault("x"), "google_failed"),
        ] {
            let res = problem(&e, None);
            let want = format!("/login?problem={want}");
            assert_eq!(res.headers()[header::LOCATION], want, "{e}");
            assert_eq!(res.status(), 303);
        }
    }

    /// A browser can begin with the other version of KataLab, and come back to this one.
    #[test]
    fn an_attempt_looks_as_it_always_did() {
        let raw = r#"{"State":"s","Nonce":"n","Verifier":"v","Next":"/rustlings"}"#;
        let kept = Kept::read(&BASE64_URL_SAFE_NO_PAD.encode(raw)).unwrap();
        assert_eq!(
            (kept.state.as_str(), kept.next.as_str()),
            ("s", "/rustlings")
        );
        assert_eq!(kept.account, "");
        let written = BASE64_URL_SAFE_NO_PAD.decode(kept.write().unwrap());
        assert_eq!(written.unwrap(), raw.as_bytes());
        assert_eq!(Kept::read("no attempt"), None);
    }

    #[test]
    fn nobody_is_led_away() {
        for (next, want) in [
            ("/rustlings?a=%zz#b", "/rustlings?a=%zz#b"),
            ("/über/uns", "/über/uns"),
            ("/a%20b", "/a%20b"),
            ("", "/"),
            ("rustlings", "/"),
            ("https://other.site/", "/"),
            ("//other.site/", "/"),
            ("/\\other.site/", "/"),
            ("/\t/other.site/", "/"),
            ("/a%zz", "/"),
            ("/a%2", "/"),
            ("/a#%", "/"),
        ] {
            assert_eq!(own_path(next), want, "{next}");
        }
    }

    #[test]
    fn where_it_goes() {
        for (to, want) in [
            ("/", "/"),
            ("/a/b?c=/../d", "/a/b?c=/../d"),
            ("/a/./b//c/../", "/a/b/"),
            ("/a/..//other.site", "/other.site"),
            ("/..", "/"),
            ("/über uns", "/%c3%bcber uns"),
            ("https://id.test/a/../b", "https://id.test/a/../b"),
        ] {
            assert_eq!(location(to), want, "{to}");
        }
    }
}

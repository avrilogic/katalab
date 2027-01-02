//! The cookies, and the check of every call.

use std::sync::Arc;

use axum::http::{HeaderMap, HeaderValue, header};
use connectrpc::interceptor::{
    Next, NextStream, PayloadStream, RequestHead, StreamRequest, StreamResponse, UnaryRequest,
    UnaryResponse,
};
use connectrpc::{ConnectError, Interceptor, ServiceResult};
use futures_util::{StreamExt, stream};
use katalab_api::v1 as pb;
use katalab_core::account::{Caller, GUEST_LENGTH, SESSION_LENGTH, WAY_LENGTH};
use katalab_core::kernel::{Actor, Duration, Error, Kind};

use super::Handler;
use crate::rpcx::{Guest, address_of, household, to_connect};

/// The session cookie.
pub const COOKIE_NAME: &str = "katalab_session";

/// Recognises a browser without an account. It comes with the first run.
pub const GUEST_COOKIE: &str = "katalab_guest";

// Who may call what. A call that is in neither list, also of a service somebody adds
// later, needs a session.

const PUBLIC: [&str; 12] = [
    pb::SITE_SERVICE_GET_SITE_SPEC.procedure,
    pb::ACCOUNT_SERVICE_SIGN_IN_SPEC.procedure,
    pb::ACCOUNT_SERVICE_REGISTER_SPEC.procedure,
    pb::ACCOUNT_SERVICE_CONFIRM_REGISTRATION_SPEC.procedure,
    pb::ACCOUNT_SERVICE_REQUEST_PASSWORD_SPEC.procedure,
    pb::ACCOUNT_SERVICE_RESET_PASSWORD_SPEC.procedure,
    // Nobody has a session here yet, or any more; a secret from a mail stands in for it
    // (spec 013).
    pb::ACCOUNT_SERVICE_CONFIRM_GOOGLE_SPEC.procedure,
    pb::ACCOUNT_SERVICE_DISCONNECT_GOOGLE_SPEC.procedure,
    // Whoever cannot go on for the moment can always leave.
    pb::ACCOUNT_SERVICE_SIGN_OUT_SPEC.procedure,
    // Somebody came back from idp and is asked something; the cookie of that way stands
    // in for a session (spec 015).
    pb::ACCOUNT_SERVICE_GET_NEWCOMER_SPEC.procedure,
    pb::ACCOUNT_SERVICE_JOIN_AS_NEWCOMER_SPEC.procedure,
    pb::ACCOUNT_SERVICE_LINK_NEWCOMER_SPEC.procedure,
];

const FOR_GUESTS: [&str; 8] = [
    pb::COURSE_SERVICE_LIST_COURSES_SPEC.procedure,
    pb::COURSE_SERVICE_GET_EXERCISE_SPEC.procedure,
    pb::COURSE_SERVICE_GET_SOLUTION_SPEC.procedure,
    pb::RUN_SERVICE_CHECK_SOLUTION_SPEC.procedure,
    pb::COURSE_SERVICE_COMPLETE_LESSON_SPEC.procedure,
    pb::COURSE_SERVICE_TICK_DESIGN_SPEC.procedure,
    pb::COURSE_SERVICE_GET_DESIGN_EXAMPLE_SPEC.procedure,
    // Who finds a bug should not need an account to say so (spec 012).
    pb::REPORT_SERVICE_SUBMIT_REPORT_SPEC.procedure,
];

/// The calls of guests that leave a trace, like solving something; the first of them makes
/// the guest's cookie.
const WELCOMING: [&str; 3] = [
    pb::RUN_SERVICE_CHECK_SOLUTION_SPEC.procedure,
    pb::COURSE_SERVICE_COMPLETE_LESSON_SPEC.procedure,
    pb::COURSE_SERVICE_TICK_DESIGN_SPEC.procedure,
];

/// The value of a cookie, empty if there is none. It reads bytes: another program on this
/// domain may have put anything into a cookie of its own.
pub(super) fn cookie_of<'a>(headers: &'a HeaderMap, name: &str) -> &'a str {
    let all = headers.get_all(header::COOKIE).iter();
    all.flat_map(|line| line.as_bytes().split(|b| *b == b';'))
        .filter_map(|part| {
            let mut halves = part.trim_ascii().splitn(2, |b| *b == b'=');
            let named = halves.next()?.trim_ascii() == name.as_bytes();
            let value = halves.next().unwrap_or_default();
            let bare = value
                .strip_prefix(b"\"")
                .and_then(|v| v.strip_suffix(b"\""));
            let value = bare.unwrap_or(value);
            (named && value.iter().copied().all(fits)).then_some(value)
        })
        .find_map(|value| std::str::from_utf8(value).ok())
        .unwrap_or_default()
}

/// Whether a byte may stand in a cookie.
fn fits(b: u8) -> bool {
    matches!(b, b' '..=b'~') && !matches!(b, b'"' | b';' | b'\\')
}

impl Handler {
    /// One that scripts cannot read. Without a value it is removed.
    pub(super) fn cookie(&self, name: &str, value: &str, length: Duration) -> HeaderValue {
        let max_age = match value {
            "" => 0,
            _ => length.whole_seconds(),
        };
        let secure = if self.cookie_secure { "; Secure" } else { "" };
        let text =
            format!("{name}={value}; Path=/; Max-Age={max_age}; HttpOnly{secure}; SameSite=Lax");
        HeaderValue::try_from(text).unwrap_or_else(|_| {
            tracing::error!(name, "a cookie with a value that cannot be sent");
            HeaderValue::from_static("")
        })
    }

    pub(super) fn session_cookie(&self, token: &str) -> HeaderValue {
        self.cookie(COOKIE_NAME, token, SESSION_LENGTH)
    }

    /// The name of the cookie with the token of a way to idp and back. Over https no other
    /// host can set it: `__Host-`.
    fn way_name(&self) -> &'static str {
        match self.cookie_secure {
            true => "__Host-katalab_way",
            false => "katalab_way",
        }
    }

    /// For the token of a way; an empty one removes it.
    pub(super) fn way_cookie(&self, token: &str) -> HeaderValue {
        self.cookie(self.way_name(), token, WAY_LENGTH)
    }

    pub(super) fn way_of<'a>(&self, headers: &'a HeaderMap) -> &'a str {
        cookie_of(headers, self.way_name())
    }
}

/// Finds out who calls, and lets them through if they may. Handlers find them with
/// [`crate::rpcx::actor`], and [`crate::rpcx::guest`] whom they were before.
pub struct Authorize(pub Arc<Handler>);

/// The cookie of a guest whom nobody knew before; it goes out with the answer, whatever
/// that is.
#[derive(Clone)]
struct Welcomed(HeaderValue);

impl Authorize {
    async fn enter(&self, head: &mut RequestHead<'_>) -> Result<(), Error> {
        let (service, path) = (&self.0.service, head.path());
        if PUBLIC.contains(&path) {
            return Ok(());
        }
        let guest = cookie_of(head.headers(), GUEST_COOKIE);
        let no = match service
            .authenticate(cookie_of(head.headers(), COOKIE_NAME))
            .await
        {
            Ok(caller) => {
                if path == pb::COURSE_SERVICE_ADOPT_GUEST_SPEC.procedure {
                    let before = match service.guest(guest).await {
                        Err(e) if e.is(Kind::Unauthenticated) => Actor::default(),
                        before => before?,
                    };
                    head.extensions_mut().insert(Guest(before));
                }
                head.extensions_mut().insert(caller.actor());
                head.extensions_mut().insert(caller);
                return Ok(());
            }
            Err(e) => e,
        };
        if !no.is(Kind::Unauthenticated) || !FOR_GUESTS.contains(&path) {
            return Err(no);
        }
        let mut actor = service.guest(guest).await?;
        // Looking around leaves no trace; the first run needs a name.
        if actor.id.is_nil() && WELCOMING.contains(&path) {
            let from = address_of(head.peer_addr(), head.headers(), self.0.trust_proxy);
            let token;
            (actor, token) = service.welcome(&household(&from)).await?;
            let cookie = self.0.cookie(GUEST_COOKIE, &token, GUEST_LENGTH);
            head.extensions_mut().insert(Welcomed(cookie));
        }
        head.extensions_mut().insert(actor);
        Ok(())
    }
}

#[connectrpc::async_trait]
impl Interceptor for Authorize {
    async fn intercept_head(&self, head: &mut RequestHead<'_>) -> Result<(), ConnectError> {
        self.enter(head).await.map_err(to_connect)
    }

    async fn intercept_unary(
        &self,
        req: UnaryRequest,
        next: Next<'_>,
    ) -> Result<UnaryResponse, ConnectError> {
        let guest = req.ctx.extensions().get().cloned();
        welcoming(guest, next.run(req).await)
    }

    async fn intercept_streaming(
        &self,
        req: StreamRequest,
        inbound: PayloadStream,
        next: NextStream<'_>,
    ) -> Result<StreamResponse, ConnectError> {
        let Some(caller) = req.ctx.extensions().get::<Caller>().cloned() else {
            let guest = req.ctx.extensions().get().cloned();
            return welcoming(guest, next.run(req, inbound).await);
        };
        let service = self.0.service.clone();
        let mut ended = Box::pin(async move { service.ends(&caller).await });
        let res = tokio::select! {
            biased;
            why = &mut ended => return Err(to_connect(why)),
            res = next.run(req, inbound) => res?,
        };
        Ok(res.map_body(|body| while_they_may(body, ended)))
    }
}

/// An answer, with the cookie of a new guest if it is one.
fn welcoming<B>(guest: Option<Welcomed>, mut answer: ServiceResult<B>) -> ServiceResult<B> {
    if let Some(Welcomed(cookie)) = guest {
        let headers = match &mut answer {
            Ok(res) => &mut res.headers,
            Err(e) => e.response_headers_mut(),
        };
        headers.append(header::SET_COOKIE, cookie);
    }
    answer
}

/// An answer that stays open until idp says that they do not go on. Then the page hears
/// why, and not only that it has ended.
fn while_they_may(
    body: PayloadStream,
    ended: impl Future<Output = Error> + Send + Unpin + 'static,
) -> PayloadStream {
    Box::pin(stream::unfold(Some((body, ended)), async |open| {
        let (mut body, mut ended) = open?;
        tokio::select! {
            biased;
            why = &mut ended => Some((Err(to_connect(why)), None)),
            next = body.next() => Some((next?, Some((body, ended)))),
        }
    }))
}

#[cfg(test)]
mod tests {
    use axum::http::Extensions;
    use connectrpc::{CodecFormat, ErrorCode, Payload, Response};
    use katalab_core::kernel::refusal;

    use super::super::tests::{handler, service};
    use super::*;

    /// Who nobody knows may do what is for everybody, and for guests if there are any. A
    /// call that nobody put on a list needs a session.
    #[tokio::test]
    async fn without_a_session() {
        for guests in [true, false] {
            let mut service = service().await;
            service.options.guests = guests;
            let door = Authorize(handler(service));
            for (path, enters, acts) in [
                ("/katalab.v1.SiteService/GetSite", true, false),
                ("/katalab.v1.AccountService/SignOut", true, false),
                ("/katalab.v1.CourseService/ListCourses", guests, guests),
                ("/katalab.v1.CourseService/SaveWork", false, false),
                ("/katalab.v1.CourseService/AdoptGuest", false, false),
                ("/katalab.v1.AccountService/GetMe", false, false),
                ("/katalab.v1.AddedService/Later", false, false),
            ] {
                let (headers, mut known) = (HeaderMap::new(), Extensions::new());
                let mut head = RequestHead::new(path, &headers, &mut known);
                let done = door.intercept_head(&mut head).await;
                let code = done.err().map(|e| e.code);
                let want = (!enters).then_some(ErrorCode::Unauthenticated);
                assert_eq!(code, want, "{path} {guests}");
                let guest = Actor {
                    guest: true,
                    ..Default::default()
                };
                assert_eq!(known.get::<Actor>(), acts.then_some(&guest), "{path}");
            }
        }
    }

    fn sent(lines: &[&'static [u8]]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for line in lines {
            let line = HeaderValue::from_bytes(line).unwrap();
            headers.append(header::COOKIE, line);
        }
        headers
    }

    #[test]
    fn a_cookie_is_found() {
        for (lines, want) in [
            (vec![], ""),
            (vec![b"katalab_session=abc".as_slice()], "abc"),
            (vec![b"a=1;  katalab_session=a=b ; c"], "a=b"),
            (vec![b"a=1", b"katalab_session=\"abc\""], "abc"),
            (vec![b"xkatalab_session=1; katalab_sessions=2"], ""),
            (vec![b"katalab_session=1; katalab_session=2"], "1"),
            (vec![b"katalab_session; katalab_session=2"], ""),
            // Not one of ours, and in no charset.
            (vec![b"theme=gr\xfcn; katalab_session=abc"], "abc"),
            (vec![b"katalab_session=\xfc; katalab_session=abc"], "abc"),
        ] {
            let headers = sent(&lines);
            assert_eq!(cookie_of(&headers, COOKIE_NAME), want, "{lines:?}");
        }
    }

    fn message() -> Result<Payload, ConnectError> {
        Ok(Payload::new(Default::default(), CodecFormat::Json))
    }

    #[tokio::test]
    async fn a_stream_ends_with_the_right_to_it() {
        let (end, ended) = tokio::sync::oneshot::channel::<()>();
        let body = stream::iter([message()]).chain(stream::pending());
        let ended = Box::pin(async {
            let _ = ended.await;
            refusal(Kind::Forbidden, "idp has closed your account")
        });
        let mut body = while_they_may(Box::pin(body), ended);
        assert!(body.next().await.unwrap().is_ok());
        end.send(()).unwrap();
        let why = body.next().await.unwrap().unwrap_err();
        assert_eq!(why.code, ErrorCode::PermissionDenied);
        assert_eq!(why.message.unwrap(), "idp has closed your account");
        assert!(body.next().await.is_none());

        let mut body = while_they_may(Box::pin(stream::empty()), Box::pin(std::future::pending()));
        assert!(body.next().await.is_none(), "it ends by itself, too");
    }

    /// A new guest is known from now on, also if their first run came to nothing.
    #[test]
    fn a_new_guest_gets_the_cookie_with_every_answer() {
        let guest = || Some(Welcomed(HeaderValue::from_static("katalab_guest=t")));
        let well = welcoming(guest(), Ok(Response::new(()))).unwrap();
        assert_eq!(well.headers[header::SET_COOKIE], "katalab_guest=t");
        let badly = welcoming::<()>(guest(), Err(ConnectError::not_found("no"))).unwrap_err();
        let headers = badly.response_headers();
        assert_eq!(headers[header::SET_COOKIE], "katalab_guest=t");
        let known = welcoming(None, Ok(Response::new(()))).unwrap();
        assert!(known.headers.is_empty());
    }

    /// A call is open to everybody, or to guests, and then it is on one list.
    #[test]
    fn the_lists_do_not_overlap() {
        assert!(FOR_GUESTS.iter().all(|call| !PUBLIC.contains(call)));
        assert!(WELCOMING.iter().all(|call| FOR_GUESTS.contains(call)));
    }
}

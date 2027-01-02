//! What every Connect service shares: how an error becomes a Connect code, the signed-in
//! actor of a call, and where a caller is in the network.

use std::net::{IpAddr, SocketAddr};

use axum::http::HeaderMap;
use buffa_types::google::protobuf::Timestamp;
use connectrpc::{ConnectError, ErrorCode, RequestContext};
use katalab_core::kernel::{Actor, Error, Kind, Result as Checked, Time, Uuid, refusal};

/// A refusal keeps its text; a fault is logged and answered without details.
pub fn to_connect(e: Error) -> ConnectError {
    let (kind, msg) = match e {
        Error::Refusal { kind, msg, cause } => {
            if let Some(cause) = cause.map(|c| c.to_string()).filter(|c| !c.is_empty()) {
                tracing::warn!(error = %cause, answer = %msg, "refused");
            }
            (kind, msg)
        }
        Error::Fault(e) => {
            tracing::error!(error = %e, "request failed");
            return ConnectError::internal("internal error");
        }
    };
    let code = match kind {
        Kind::Invalid => ErrorCode::InvalidArgument,
        Kind::NotFound => ErrorCode::NotFound,
        Kind::Unauthenticated => ErrorCode::Unauthenticated,
        Kind::Forbidden => ErrorCode::PermissionDenied,
        Kind::Exists => ErrorCode::AlreadyExists,
        Kind::Precondition => ErrorCode::FailedPrecondition,
        Kind::Conflict => ErrorCode::Aborted,
        Kind::Exhausted => ErrorCode::ResourceExhausted,
        Kind::Unavailable => ErrorCode::Unavailable,
    };
    ConnectError::new(code, msg)
}

/// The signed-in actor. The sign-in interceptor lets no call through without one, so a
/// missing actor is a mistake in the wiring.
pub fn actor(ctx: &RequestContext) -> Result<Actor, ConnectError> {
    let found = ctx.extensions().get::<Actor>().cloned();
    found.ok_or_else(|| {
        tracing::error!(path = ctx.path(), "call without an actor");
        ConnectError::internal("internal error")
    })
}

/// The guest whom this browser was before signing in.
#[derive(Clone)]
pub struct Guest(pub Actor);

/// That guest; the nobody if there was none.
pub fn guest(ctx: &RequestContext) -> Actor {
    let found = ctx.extensions().get::<Guest>();
    found.map(|g| g.0.clone()).unwrap_or_default()
}

/// Does it to its end, in a task of its own: a closed tab drops a handler, but must not
/// drop the second half of what it began, such as the mail about a new password.
pub async fn whole<T: Send + 'static>(
    work: impl Future<Output = Checked<T>> + Send + 'static,
) -> Checked<T> {
    tokio::spawn(work).await.unwrap_or_else(|e| Err(e.into()))
}

/// The caller's network address, for limits. `trust_proxy` takes it from X-Forwarded-For;
/// only behind a proxy that sets it. Of an IPv6 address it is the /64, which is what one
/// household gets.
pub fn client(ctx: &RequestContext, trust_proxy: bool) -> String {
    household(&address(ctx, trust_proxy))
}

/// The whole one, for whoever does the counting elsewhere.
pub fn address(ctx: &RequestContext, trust_proxy: bool) -> String {
    address_of(ctx.peer_addr(), ctx.headers(), trust_proxy)
}

/// The same for plain HTTP.
pub fn address_of(peer: Option<SocketAddr>, headers: &HeaderMap, trust_proxy: bool) -> String {
    let peer = peer.map(|p| p.ip().to_string()).unwrap_or_default();
    // The last entry is the proxy's; earlier ones come from the client.
    let last = headers.get_all("x-forwarded-for").iter().next_back();
    let hop = last.and_then(|v| v.to_str().ok()?.split(',').next_back());
    plain(hop.filter(|_| trust_proxy).unwrap_or(&peer).trim())
}

fn plain(address: &str) -> String {
    let bare = address.split('%').next().unwrap_or_default();
    match bare.parse::<IpAddr>() {
        Ok(ip) => ip.to_canonical().to_string(),
        Err(_) => address.to_owned(),
    }
}

/// What limits count by.
pub fn household(address: &str) -> String {
    match address.parse::<IpAddr>() {
        Ok(IpAddr::V6(ip)) => {
            let net = std::net::Ipv6Addr::from(u128::from(ip) >> 64 << 64);
            format!("{net}/64")
        }
        _ => address.to_owned(),
    }
}

/// Parses an id of a request. What is no id cannot exist.
pub fn id(s: &str) -> Result<Uuid, ConnectError> {
    Uuid::parse_str(s).map_err(|_| {
        to_connect(refusal(
            Kind::NotFound,
            format!("there is nothing with the id {s:?}"),
        ))
    })
}

/// Converts a time.
pub fn time(t: Time) -> Timestamp {
    Timestamp {
        seconds: t.unix_timestamp(),
        nanos: t.nanosecond().cast_signed(),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    #[test]
    fn where_a_caller_is() {
        for (peer, forwarded, trust, want) in [
            ("192.0.2.1:1234", "", true, "192.0.2.1"),
            ("192.0.2.1:1234", "198.51.100.7", false, "192.0.2.1"),
            (
                "10.0.4.1:1234",
                "203.0.113.9, 198.51.100.7",
                true,
                "198.51.100.7",
            ),
            (
                "[2001:db8:1:2:3:4:5:6]:1234",
                "",
                false,
                "2001:db8:1:2::/64",
            ),
            ("[::ffff:192.0.2.1]:1234", "", false, "192.0.2.1"),
        ] {
            let mut headers = HeaderMap::new();
            if !forwarded.is_empty() {
                headers.insert("x-forwarded-for", HeaderValue::from_static(forwarded));
            }
            let got = address_of(peer.parse().ok(), &headers, trust);
            assert_eq!(household(&got), want, "{peer} {forwarded}");
        }
        // idp counts for itself, and wants the whole one.
        let peer = "[2001:db8:1:2:3:4:5:6]:1234".parse().ok();
        let whole = address_of(peer, &HeaderMap::new(), false);
        assert_eq!(whole, "2001:db8:1:2:3:4:5:6");
    }

    #[test]
    fn a_fault_says_nothing() {
        let fault = to_connect(std::io::Error::other("the password is 1234").into());
        assert_eq!(fault.message.as_deref(), Some("internal error"));
        let no = to_connect(refusal(Kind::Precondition, "not yet"));
        assert_eq!(no.code, ErrorCode::FailedPrecondition);
        assert_eq!(no.message.as_deref(), Some("not yet"));
    }
}

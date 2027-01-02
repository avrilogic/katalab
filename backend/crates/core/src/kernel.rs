//! The few words every module shares: errors with a kind, the actor of a
//! call, the clock and the source of ids.

use std::error::Error as Cause;
use std::fmt;

pub use async_trait::async_trait;
pub use time::Duration;
pub use uuid::Uuid;

/// What went wrong in terms of the domain. The rpc edge turns it into a
/// Connect code (`rpcx.rs` in the server), nobody else does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The input breaks a rule on its own.
    Invalid,
    /// There is no such thing, or it belongs to somebody else.
    NotFound,
    /// Nobody is signed in.
    Unauthenticated,
    /// The actor may not do this.
    Forbidden,
    /// A name that must be unique is taken.
    Exists,
    /// The state does not allow it.
    Precondition,
    /// Somebody changed it since the caller read it.
    Conflict,
    /// A limit is reached for now.
    Exhausted,
    /// Something this needs does not work at the moment.
    Unavailable,
}

/// A refusal carries a text for the caller. A fault is everything else: it is
/// logged and the caller learns nothing about it.
///
/// Like `anyhow::Error`, this type does not implement `std::error::Error`, so
/// that `?` turns any other error into a fault.
#[derive(Debug)]
pub enum Error {
    Refusal {
        kind: Kind,
        msg: String,
        /// What the caller does not read: it is for the log, or for who has to
        /// tell one refusal from another ([`Error::cause`]).
        cause: Option<Box<dyn Cause + Send + Sync>>,
    },
    Fault(Box<dyn Cause + Send + Sync>),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Builds a refusal. The text says what is wrong and what to do.
pub fn refusal(kind: Kind, msg: impl Into<String>) -> Error {
    Error::Refusal {
        kind,
        msg: msg.into(),
        cause: None,
    }
}

/// A fault with a text of its own, for the log.
pub fn fault(msg: impl Into<String>) -> Error {
    Error::Fault(msg.into().into())
}

impl Error {
    /// The kind of a refusal.
    pub fn kind(&self) -> Option<Kind> {
        match self {
            Error::Refusal { kind, .. } => Some(*kind),
            Error::Fault(_) => None,
        }
    }

    pub fn is(&self, kind: Kind) -> bool {
        self.kind() == Some(kind)
    }

    /// The same refusal with its reason. A fault stays as it is.
    pub fn because(self, why: impl Into<Box<dyn Cause + Send + Sync>>) -> Error {
        match self {
            Error::Refusal { kind, msg, .. } => Error::Refusal {
                kind,
                msg,
                cause: Some(why.into()),
            },
            fault => fault,
        }
    }

    /// What is behind it, if it is of this type: the cause of a refusal, or the fault.
    pub fn cause<T: Cause + 'static>(&self) -> Option<&T> {
        match self {
            Error::Refusal { cause, .. } => cause.as_ref()?.downcast_ref(),
            Error::Fault(e) => e.downcast_ref(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Refusal { msg, .. } => f.write_str(msg),
            Error::Fault(e) => e.fmt(f),
        }
    }
}

impl<E: Cause + Send + Sync + 'static> From<E> for Error {
    fn from(e: E) -> Self {
        Error::Fault(Box::new(e))
    }
}

/// Who makes the call. Every store method over owned data takes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Actor {
    pub id: Uuid,
    pub admin: bool,
    /// A browser without an account. Its id is nil as long as it has done
    /// nothing that has to be remembered.
    pub guest: bool,
    /// What idp is called if it keeps an eye on them and was not heard for a
    /// quarter of an hour: then nobody knows whether they are still an admin.
    pub silent: String,
}

impl Actor {
    /// Refuses who may not look after this installation now.
    pub fn manages(&self) -> Result<()> {
        if !self.admin {
            return Err(refusal(Kind::Forbidden, "only an admin can do this"));
        }
        if !self.silent.is_empty() {
            let msg = format!(
                "{} has not answered for a while, so nobody knows whether you are still an admin here; this goes on by itself once it is back",
                self.silent
            );
            return Err(refusal(Kind::Unavailable, msg));
        }
        Ok(())
    }
}

/// What a module does for another one that it does not know; `app` puts it in.
pub type Doing<T> = std::pin::Pin<Box<dyn Future<Output = T> + Send>>;

/// A point in time, always in UTC.
pub type Time = time::OffsetDateTime;

/// Returns the current time. The core never reads a clock itself.
pub type Clock = std::sync::Arc<dyn Fn() -> Time + Send + Sync>;

/// Returns a new id. The ids ascend with time (UUIDv7), so sorting by id
/// sorts by creation.
pub type Ids = std::sync::Arc<dyn Fn() -> Uuid + Send + Sync>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_may_have_a_cause_and_keeps_its_words() {
        let e = refusal(Kind::Forbidden, "no").because(std::io::Error::other("why"));
        assert!(e.is(Kind::Forbidden) && e.to_string() == "no");
        assert!(e.cause::<std::io::Error>().is_some());
        let fault: Error = std::io::Error::other("secret").into();
        assert!(fault.kind().is_none() && fault.cause::<std::io::Error>().is_some());
    }

    #[test]
    fn who_manages() {
        let mut a = Actor::default();
        assert!(a.manages().unwrap_err().is(Kind::Forbidden));
        a.admin = true;
        assert!(a.manages().is_ok());
        a.silent = "idp".into();
        assert!(a.manages().unwrap_err().is(Kind::Unavailable));
    }
}

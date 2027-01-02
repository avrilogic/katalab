//! The use cases' own words, and the service that holds them.

use std::sync::Arc;

use super::throttle::{Quota, Throttle};
use super::*;
use crate::kernel::{Actor, Clock, Duration, Ids, Time};

/// How many ways to idp one network address may begin within [`WAY_LENGTH`].
const MAX_BEGUN: usize = 60;

/// What the operator has switched on.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Lets people make accounts by themselves.
    pub registration: bool,
    /// They may look around and run code without an account.
    pub guests: bool,
    /// The public address, for the links in mails.
    pub url: String,
    /// What people call the identity provider that is configured by hand.
    pub idp_name: String,
}

/// Holds the use cases.
pub struct Service {
    pub store: Arc<dyn Store>,
    pub secrets: Arc<dyn Secrets>,
    pub now: Clock,
    pub new_id: Ids,
    pub options: Options,
    /// This, Google and the idp may be none: not set up.
    pub mailer: Option<Arc<dyn Mailer>>,
    /// None: nobody is told.
    pub news: Option<Arc<dyn News>>,
    pub google: Option<Arc<dyn Google>>,
    pub idp: Option<Arc<dyn Idp>>,
    /// The connection with idp, if one is possible; then `idp` is none.
    pub line: Option<Arc<dyn Line>>,
    pub line_from: LineFrom,

    pub(super) throttle: Throttle,
    pub(super) mails_to: Quota,
    pub(super) mails_from: Quota,
    pub(super) guests_from: Quota,
    /// Those that came back from the identity provider.
    pub(super) attempts: Quota,
    /// The ways to idp.
    pub(super) begun: Quota,
    /// Checked for unknown e-mails, so they take as long as a wrong password.
    pub(super) decoy: String,
}

impl Service {
    /// A ready service for who signs in with a password. Everything else is none, until
    /// somebody sets it.
    pub async fn new(
        store: Arc<dyn Store>,
        secrets: Arc<dyn Secrets>,
        now: Clock,
        new_id: Ids,
    ) -> Service {
        let decoy = secrets.hash_password("decoy").await;
        Service {
            store,
            secrets,
            now,
            new_id,
            options: Options::default(),
            mailer: None,
            news: None,
            google: None,
            idp: None,
            line: None,
            line_from: LineFrom::Nowhere,
            throttle: Throttle::new(),
            mails_to: Quota::new(3, Duration::HOUR),
            mails_from: Quota::new(10, Duration::HOUR),
            guests_from: Quota::new(100, Duration::HOUR),
            attempts: Quota::new(1, ATTEMPT_LENGTH),
            begun: Quota::new(MAX_BEGUN, WAY_LENGTH),
            decoy,
        }
    }
}

/// Somebody who is signed in.
#[derive(Clone, Debug)]
pub struct Caller {
    pub account: Account,
    /// The session's.
    pub token: String,
    /// What idp is called while it was not heard for a quarter of an hour, and this is
    /// why they cannot manage anything; empty: all is well.
    pub silent: String,
    pub(super) since: Time,
    pub(super) sid: String,
    /// Who they are at idp, what that is called, and whether KataLab is connected with it
    /// now.
    pub(super) at: Subject,
    pub(super) idp: String,
    pub(super) connected: bool,
}

impl Caller {
    /// What other modules know of them.
    pub fn actor(&self) -> Actor {
        Actor {
            id: self.account.id,
            admin: self.account.admin,
            guest: false,
            silent: self.silent.clone(),
        }
    }
}

/// How coming back from idp ended: with one of `session`, `newcomer`, `take_back` and
/// `problem`, or with none of them, and it is done.
#[derive(Clone, Debug, Default)]
pub struct Arrival {
    pub wish: Option<Wish>,
    /// The path to go to.
    pub next: String,
    /// The token of a new session, and whose it is.
    pub session: String,
    pub account: Option<Account>,
    /// The token of a way that waits for what they decide, and the one of a way that waits
    /// for a password for here.
    pub newcomer: String,
    pub take_back: String,
    pub problem: Option<Problem>,
}

/// How typing address and password ended: as if they had come back from idp, or they go
/// there now.
#[derive(Clone, Debug, Default)]
pub struct SignInEnd {
    pub arrival: Arrival,
    /// Where, and the token of that way.
    pub address: String,
    pub away: String,
}

/// Whether somebody from idp may open an account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opening {
    Allowed,
    /// Their address has an account that is kept here, which is theirs to connect and
    /// nobody's to take over.
    Taken,
    NoAddress,
    /// Registration is switched off.
    Closed,
}

/// What the command says about one account.
#[derive(Clone, PartialEq, Eq)]
pub struct TakenBack {
    pub email: String,
    /// Its new one; empty: it was left alone, for another account here has the same
    /// address.
    pub password: String,
}

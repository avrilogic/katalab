//! What the accounts need from outside.

use super::*;
use crate::kernel::{Result, Time, Uuid, async_trait};

/// Keeps accounts and sessions. Every method is one transaction.
#[async_trait]
pub trait Store: Send + Sync {
    /// Adds an account; `Exists` if another one that is kept here has the e-mail. It
    /// removes accounts that have ended.
    async fn insert(&self, a: &Account) -> Result<()>;
    /// All with this address: one at most is kept here.
    async fn by_email(&self, email: &str) -> Result<Vec<Account>>;
    /// `NotFound` if there is none. An expired one is none.
    async fn by_session(&self, token_hash: &[u8], now: Time) -> Result<Visit>;
    async fn list(&self) -> Result<Vec<Account>>;
    /// `NotFound` if there is none.
    async fn by_id(&self, id: Uuid) -> Result<Account>;
    /// Stores a session. It forgets expired ones, and removes accounts that have ended.
    async fn start_session(&self, s: &Session) -> Result<()>;
    async fn end_session(&self, token_hash: &[u8]) -> Result<()>;
    /// Stores the hash and ends every session except `keep`. Like all that end sessions
    /// it returns those at idp that they hung on.
    async fn set_password(&self, id: Uuid, hash: &str, keep: Option<&[u8]>) -> Result<Vec<String>>;
    /// `NotFound` if there is none.
    async fn by_google(&self, sub: &str) -> Result<Account>;
    async fn link_google(&self, id: Uuid, sub: &str) -> Result<()>;
    /// Forgets the Google identity and ends every session.
    async fn unlink_google(&self, id: Uuid) -> Result<Vec<String>>;
    /// `NotFound` if there is none.
    async fn by_idp(&self, who: &Subject) -> Result<Account>;
    /// Connects an account and starts a session (if any); `Exists` if one of the two is
    /// connected already.
    async fn link_idp(&self, id: Uuid, who: &Subject, s: Option<&Session>) -> Result<()>;
    /// Forgets the identity and ends every session except `keep`, which hangs on nothing
    /// at idp any more.
    async fn unlink_idp(&self, id: Uuid, keep: &[u8]) -> Result<Vec<String>>;
    /// All who are connected with somebody at an issuer.
    async fn linked_with(&self, issuer: &str) -> Result<Vec<Account>>;
    /// Counts those beside `id` whose account goes on: it does not end by itself and is
    /// not held.
    async fn other_admins(&self, id: Uuid) -> Result<u64>;
    /// Removes the account with sessions, links, mails and everything that hangs on it.
    /// `gone`, if set, counts for [`Departures`].
    async fn delete(&self, a: &Account, gone: Option<Time>) -> Result<Vec<String>>;

    /// Forgets who came back from idp and is asked something.
    async fn forget_ways_of(&self, who: &Subject) -> Result<()>;
    /// Forgets the identity of `who` and ends the sessions that hang on it; `NotFound`
    /// if there is none.
    async fn separate(&self, who: &Subject) -> Result<()>;
    /// Lets an account wait for the yes of an admin.
    async fn hold(&self, id: Uuid, now: Time) -> Result<()>;
    /// Counts those gone after `since`, and forgets the older ones.
    async fn departures(&self, since: Time) -> Result<Departures>;

    /// Adds an account and starts its first session; `Exists` if its identity is
    /// connected already.
    async fn join(&self, a: &Account, s: &Session) -> Result<()>;
    /// Stores what an account is called.
    async fn call_as(&self, a: &Account) -> Result<()>;
    /// Lets idp keep an account from now on: its password is deleted, it is connected
    /// with `who`, and every session except `keep` ends, which hangs on the one at idp
    /// from now on. `Exists` if one of the two is connected with somebody else,
    /// `Conflict` if it is not kept here any more.
    async fn hand_over(&self, id: Uuid, who: &Person, keep: &[u8]) -> Result<Vec<String>>;
    /// The opposite: the password counts, the connection is gone, and `keep` hangs on
    /// nothing. `Exists` if an account that is kept here has the address, `Conflict` if
    /// somebody was faster.
    async fn take_back(&self, a: &Account, hash: &str, keep: Option<&[u8]>) -> Result<Vec<String>>;
    /// Removes the connection with idp and the sessions that began there.
    async fn forget_idp(&self) -> Result<()>;
    /// How many accounts nobody else keeps.
    async fn count_kept_here(&self) -> Result<u64>;
    /// Stores a way to idp and forgets expired ones.
    async fn keep_way(&self, w: &Way, now: Time) -> Result<()>;
    /// This and the next are `NotFound` if there is none. `take_way` also removes it: of
    /// two callers one gets it.
    async fn way_by_token(&self, token_hash: &[u8], now: Time) -> Result<Way>;
    async fn take_way(&self, token_hash: &[u8], now: Time) -> Result<Way>;
    /// Stores a link and forgets expired ones; `take_link` returns and removes it,
    /// `NotFound` if it is expired, used or unknown.
    async fn put_link(&self, l: &Link, now: Time) -> Result<()>;
    async fn take_link(&self, token_hash: &[u8], p: Purpose, now: Time) -> Result<Link>;
    /// Remembers a browser and forgets those not seen since `before`.
    async fn put_guest(&self, id: Uuid, token_hash: &[u8], now: Time, before: Time) -> Result<()>;
    /// The id of that browser; `NotFound` if there is none.
    async fn guest(&self, token_hash: &[u8], now: Time, before: Time) -> Result<Uuid>;
}

/// What a letter is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Says {
    /// This and the next have a link that does it.
    ConfirmAddress,
    ChoosePassword,
    /// For who registers with an address that has an account.
    AccountExists,
    /// This and the next are for who asked for a new password.
    PasswordElsewhere,
    NoAccount,
    /// This and the next have a code for the browser that began.
    CodeForGoogle,
    CodeForIdp,
    /// Has a link that undoes it.
    GoogleConnected,
}

/// A mail that somebody waits for, or that opens something. What it says is known to who
/// sends it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Letter {
    pub says: Says,
    pub to: String,
    /// Where it leads; empty without one.
    pub link: String,
    pub code: String,
    /// What people call the identity service it is about.
    pub idp: String,
}

/// Sends letters. It returns when the mail server has taken it, and writes nothing down.
#[async_trait]
pub trait Mailer: Send + Sync {
    async fn send(&self, l: &Letter) -> Result<()>;
}

/// A thing that happens to an account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    PasswordChanged,
    /// It had none here before.
    PasswordSet,
    Connected,
    Disconnected,
    /// Somebody made it themselves. This and the next are for admins.
    Opened,
    /// Accounts wait for the yes of an admin. It names none.
    Held,
}

/// What somebody should hear of, in case it was not them. What happens at idp is not
/// here: idp tells it itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Happened {
    pub what: What,
    /// None for [`What::Held`].
    pub account: Option<Account>,
    /// What people call the one that is (dis)connected; empty otherwise.
    pub provider: String,
    /// A [`Letter`] has told it already.
    pub told: bool,
}

/// Takes it on. It does not fail: what happened stays so, told or not.
#[async_trait]
pub trait News: Send + Sync {
    async fn tell(&self, h: Happened);
}

/// Belongs to one try to sign in with another provider. The browser keeps it in a cookie
/// until it comes back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attempt {
    pub state: String,
    pub nonce: String,
    pub verifier: String,
}

/// What an identity provider sends the browser back with.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    pub state: String,
    pub code: String,
    pub issuer: String,
    pub error: String,
}

/// Signs people in at Google.
#[async_trait]
pub trait Google: Send + Sync {
    /// Returns the address to send the browser to.
    async fn begin(&self) -> Result<(String, Attempt)>;
    /// Checks what the browser brought back.
    async fn finish(&self, a: &Attempt, state: &str, code: &str) -> Result<Identity>;
}

/// Signs people in at the operator's own identity provider, whose client is configured
/// by hand.
#[async_trait]
pub trait Idp: Send + Sync {
    /// Returns the address to send the browser to. `again`: the person signs in there
    /// anew, even if the browser is signed in.
    async fn begin(&self, again: bool) -> Result<(String, Attempt)>;
    /// Checks the answer the browser brought back, except its state.
    async fn finish(&self, a: &Attempt, answer: &Answer) -> Result<Subject>;
}

/// idp, connected with KataLab by one line: it can keep accounts, and says how their
/// sessions stand. What goes wrong there is a [`Problem`].
#[async_trait]
pub trait Line: Send + Sync {
    fn state(&self) -> Connection;
    /// Which idp it is; none while there is no connection.
    fn there(&self) -> Option<There>;
    /// Takes a line and returns how the first try ended; `Invalid` if it cannot be read.
    /// An older connection goes on until the new one stands.
    async fn connect(&self, line: &str) -> Result<Connection>;
    /// The same with the line of the configuration.
    async fn try_again(&self) -> Result<Connection>;

    /// Returns where to send the browser and what `finish` needs to know again, as JSON.
    async fn begin(&self, e: &Errand) -> Result<(String, String)>;
    /// Says who came back with this answer, the query of the callback. It waits until idp
    /// has told KataLab itself of the sign-in.
    async fn finish(&self, trip: &str, answer: &str) -> Result<Person>;
    /// Asks whether these are the address and the password of somebody there.
    async fn sign_in(&self, t: &Typing) -> Result<Typed>;
    /// Changes it there. If it returns an address, nothing is changed: they do it on idp's
    /// own page.
    async fn change_password(&self, c: &Change) -> Result<Option<String>>;

    // The rest answers from memory.

    /// How a session at idp stands.
    async fn session(&self, sid: &str) -> Standing;
    /// The same for somebody whose session here does not hang on one.
    async fn account(&self, sub: &str) -> Standing;
    /// This and the next wait until it does not go on. Dropping them ends the waiting.
    async fn session_ends(&self, sid: &str) -> Standing;
    async fn account_ends(&self, sub: &str) -> Standing;
    /// What somebody is called there, (address, name); none: not heard yet.
    fn shown(&self, sub: &str) -> Option<(String, String)>;
    /// idp was heard lately enough to sign somebody in.
    fn heard(&self) -> bool;
    /// Says that nothing hangs on this session at idp any more.
    async fn forget(&self, sid: &str);
    /// Says that the roster says something else than before.
    fn changed(&self);
}

/// Makes and checks what must not be guessable. It is a port because it needs randomness
/// and a slow hash from outside.
#[async_trait]
pub trait Secrets: Send + Sync {
    async fn hash_password(&self, password: &str) -> String;
    async fn verify_password(&self, hash: &str, password: &str) -> bool;
    /// A first password to hand over.
    fn new_password(&self) -> String;
    /// A session token; `hash_token` is what the store keeps.
    fn new_token(&self) -> String;
    fn hash_token(&self, token: &str) -> Vec<u8>;
    /// Ten letters and digits for a person to type in.
    fn new_code(&self) -> String;
}

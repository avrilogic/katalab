//! What an account is, and what belongs to it.

use crate::kernel::{Duration, Error, Kind, Time, Uuid, refusal};

/// The shortest password a person may choose.
pub const MIN_PASSWORD: usize = 12;
/// How long a browser stays signed in.
pub const SESSION_LENGTH: Duration = Duration::days(30);
/// How long somebody may take at the identity provider.
pub const ATTEMPT_LENGTH: Duration = Duration::minutes(15);
/// How long a way to idp and back may take, and how long a page may ask somebody
/// who came back.
pub const WAY_LENGTH: Duration = Duration::minutes(15);

/// A person as an identity provider knows them: its address and its name for
/// them, which never changes. Both empty: nobody.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Subject {
    pub issuer: String,
    pub sub: String,
}

impl Subject {
    pub fn is_nobody(&self) -> bool {
        self.issuer.is_empty() && self.sub.is_empty()
    }
}

/// A person who can sign in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    /// Empty for who signs in with Google only.
    pub password_hash: String,
    /// Google's name for the person, empty if not connected.
    pub google_sub: String,
    /// The person at the operator's identity provider; nobody if not connected.
    pub idp: Subject,
    /// Who keeps name, address and password: the issuer of idp, which is that of
    /// `idp` then, or empty: KataLab (docu/architecture.md, "Who keeps an account").
    pub kept_by: String,
    pub admin: bool,
    pub created_at: Time,
    /// None for almost everybody. After it the account is no way in.
    pub ends_at: Option<Time>,
    /// Since when it waits for the yes of an admin to be deleted: its owner is gone at
    /// idp, with more others than usual.
    pub held_at: Option<Time>,
}

/// What a link in a mail is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Registering,
    NewPassword,
    /// A code instead of a link: the address of a Google account that Google does
    /// not speak for.
    ProvingGoogle,
    UndoingGoogle,
    /// A code too: it connects the account of this address with one at the
    /// operator's identity provider.
    ProvingIdp,
}

impl Purpose {
    /// Its name in the database.
    pub fn as_str(self) -> &'static str {
        match self {
            Purpose::Registering => "register",
            Purpose::NewPassword => "password",
            Purpose::ProvingGoogle => "google",
            Purpose::UndoingGoogle => "google_undo",
            Purpose::ProvingIdp => "idp",
        }
    }
}

/// What a link or a code in a mail stands for. It works once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub token_hash: Vec<u8>,
    pub purpose: Purpose,
    pub email: String,
    /// Whose it is, if they have one.
    pub account: Option<Uuid>,
    /// `name` and `password_hash` are those of a registration, `name` and `google_sub`
    /// those of a sign-in with Google, `idp` that of a connection.
    pub name: String,
    pub password_hash: String,
    pub google_sub: String,
    pub idp: Subject,
    pub expires_at: Time,
}

/// What Google says about a person.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Identity {
    pub sub: String,
    pub email: String,
    pub name: String,
    /// Google has checked, at some time, that the address is theirs.
    pub verified: bool,
    /// The domain of their Google Workspace, empty without one.
    pub hosted_domain: String,
}

/// A signed-in browser. Only the hash of its token is stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub token_hash: Vec<u8>,
    pub account_id: Uuid,
    pub created_at: Time,
    pub expires_at: Time,
    /// The session at idp that it hangs on. Empty: on none.
    pub sid: String,
}

/// What is known of a session that runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Visit {
    pub account: Account,
    /// The session at idp that it hangs on, if any.
    pub sid: String,
    /// When it began.
    pub since: Time,
}

/// Somebody who came back from idp. Issuer and sub together are the person; the
/// address is not, for it can change hands.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Person {
    pub subject: Subject,
    /// Empty unless idp has confirmed it.
    pub email: String,
    pub name: String,
    /// The session at idp that this sign-in belongs to.
    pub sid: String,
    /// What they said yes to there beyond signing in: to move or to take back.
    pub agreed: Option<Wish>,
}

/// What somebody wants at idp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wish {
    SignIn,
    SignUp,
    /// This and the others are for somebody who is signed in here: to connect the
    /// account with who they are there.
    Link,
    /// To let idp keep the account from now on.
    Move,
    /// To keep it here again.
    TakeBack,
}

impl Wish {
    /// Its name in the database.
    pub fn as_str(self) -> &'static str {
        match self {
            Wish::SignIn => "sign_in",
            Wish::SignUp => "sign_up",
            Wish::Link => "link",
            Wish::Move => "move",
            Wish::TakeBack => "take_back",
        }
    }

    pub fn parse(s: &str) -> Option<Wish> {
        [
            Wish::SignIn,
            Wish::SignUp,
            Wish::Link,
            Wish::Move,
            Wish::TakeBack,
        ]
        .into_iter()
        .find(|w| w.as_str() == s)
    }

    /// Only somebody who is signed in here can want it.
    pub fn signed_in(self) -> bool {
        !matches!(self, Wish::SignIn | Wish::SignUp)
    }
}

/// What idp needs to know of an account that moves there. It holds the hash of the
/// password and does not show itself.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Moving {
    pub email: String,
    pub name: String,
    /// Counts there only once the password was typed there. Empty: it has none.
    pub password_hash: String,
    /// They are an admin here.
    pub administrative: bool,
}

impl std::fmt::Debug for Moving {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("an account that moves")
    }
}

/// What somebody is sent to idp for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Errand {
    pub wish: Wish,
    /// Who has to come back, for [`Wish::TakeBack`]; empty otherwise.
    pub sub: String,
    /// The account, for [`Wish::Move`].
    pub moving: Option<Moving>,
}

/// A browser on its way to idp and back. It is found by the hash of a cookie, waits in
/// the database so that a new version of KataLab does not end it, and is good for one
/// return.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Way {
    pub token_hash: Vec<u8>,
    pub wish: Wish,
    /// For whoever is signed in: whose account, and the session that began it.
    pub account_id: Option<Uuid>,
    pub session_hash: Option<Vec<u8>>,
    /// The path to go to afterwards.
    pub next: String,
    /// Belongs to the [`Line`]: JSON.
    pub trip: String,
    /// Set once they are back and a page asks them something.
    pub person: Option<Person>,
    pub expires_at: Time,
}

/// What somebody typed here whose account idp may keep.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Typing {
    pub email: String,
    pub password: String,
    /// Their network, for the throttle here.
    pub client: String,
    /// Where they are in it, and what their browser says it is: idp counts wrong
    /// passwords by the first and shows them the second.
    pub address: String,
    pub agent: String,
}

/// What idp says to it: either who it is, or that they go on at an address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Typed {
    Who(Person),
    /// `trip` belongs to the address, as after [`Line::begin`].
    Elsewhere {
        address: String,
        trip: String,
    },
}

/// A new password for an account that idp keeps.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Change {
    /// The session at idp in which they do it. It goes on, and no other does.
    pub sid: String,
    pub current: String,
    pub next: String,
    /// Where they are in the network.
    pub address: String,
}

/// Why something led nowhere at idp. The page has the words for it
/// (webui/src/lib/idp.ts): a text in the address would let every link show anything on
/// the sign-in page. It travels as a fault: `error.cause::<Problem>()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// They turned back.
    Cancelled,
    /// idp cannot be used right now.
    Offline,
    /// Its answer does not hold.
    Refused,
    /// Nothing is known of this way, or not any more.
    Interrupted,
    /// The session that began it has ended, or is not the one of this browser.
    SignedOut,
    /// The person is connected with another account here.
    Taken,
    /// The account is connected with another person there.
    Already,
    /// Not who had to come back.
    SomebodyElse,
    /// idp did not tell KataLab itself of the sign-in.
    Unconfirmed,
    /// idp does not offer this, or not to KataLab.
    NotAllowed,
    /// For passwords that are typed here.
    Wrong,
    SlowDown,
    /// For changing one: idp does not know the session any more.
    NoSession,
}

impl Problem {
    pub fn as_str(self) -> &'static str {
        match self {
            Problem::Cancelled => "cancelled",
            Problem::Offline => "offline",
            Problem::Refused => "refused",
            Problem::Interrupted => "interrupted",
            Problem::SignedOut => "signed_out",
            Problem::Taken => "taken",
            Problem::Already => "connected",
            Problem::SomebodyElse => "somebody_else",
            Problem::Unconfirmed => "unconfirmed",
            Problem::NotAllowed => "not_allowed",
            Problem::Wrong => "wrong",
            Problem::SlowDown => "slow_down",
            Problem::NoSession => "no_session",
        }
    }
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the way to idp ended: {}", self.as_str())
    }
}

impl std::error::Error for Problem {}

/// Why nobody is signed in with another provider, or no mail went out, where the kind of a
/// refusal alone does not say it. It is the cause of that refusal: `error.cause::<Why>()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    NoGoogle,
    Interrupted,
    Unconfirmed,
    BadAddress,
    OtherGoogle,
    GoogleTaken,
    KeptByIdp,
    IdpSaysNo,
    Closed,
    NoMail,
    ManyMails,
    /// With what the mail server said, for the log.
    MailFailed(String),
    NoIdp,
    IdpRefused,
    IdpUnknown,
    IdpTaken,
    IdpConnected,
}

impl Why {
    /// The refusal with its words.
    pub fn refusal(self) -> Error {
        use Kind::{Exhausted, Forbidden, Invalid, Precondition, Unavailable};
        let (kind, msg) = match self {
            Why::NoGoogle => (Precondition, "signing in with Google is not set up"),
            Why::Interrupted => (Invalid, "the sign-in was interrupted; please try again"),
            Why::Unconfirmed => (Forbidden, "Google has not confirmed your e-mail address"),
            Why::BadAddress => (Invalid, "Google did not send a valid e-mail address"),
            Why::OtherGoogle => (
                Forbidden,
                "this account is connected with another Google account",
            ),
            Why::GoogleTaken => (
                Forbidden,
                "this Google account is connected with another KataLab account",
            ),
            Why::KeptByIdp => (
                Forbidden,
                "the account with this address is kept by the identity service; sign in there",
            ),
            Why::IdpSaysNo => (
                Forbidden,
                "the identity service does not let this account in",
            ),
            Why::Closed => (Precondition, "registration is switched off"),
            Why::NoMail => (Precondition, "this server sends no mails; ask its operator"),
            Why::ManyMails => (
                Exhausted,
                "too many mails for now; look into your mailbox, or try again in an hour",
            ),
            Why::MailFailed(_) => (Unavailable, "the mail could not be sent; try again later"),
            Why::NoIdp => (Precondition, "no identity provider is set up"),
            Why::IdpRefused => (Forbidden, "the identity provider did not sign you in"),
            Why::IdpUnknown => (
                Forbidden,
                "no KataLab account is connected with this account of the identity provider",
            ),
            Why::IdpTaken => (
                Forbidden,
                "this account of the identity provider is connected with another KataLab account",
            ),
            Why::IdpConnected => (
                Precondition,
                "your account is connected already; disconnect it first",
            ),
        };
        refusal(kind, msg).because(self)
    }
}

/// For the log: only what the words of the refusal do not say.
impl std::fmt::Display for Why {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Why::MailFailed(reason) => f.write_str(reason),
            _ => Ok(()),
        }
    }
}

impl std::error::Error for Why {}

/// Whether something that hangs on idp goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Is {
    /// It does.
    Goes,
    /// Not now, because idp was not heard for more than a day. It goes on by itself.
    Rests,
    /// This session has ended at idp, for good.
    Over,
    /// idp has closed the account, or lets them use KataLab no more. That can change.
    Closed,
}

/// How a session or an account stands at idp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standing {
    pub is: Is,
    /// What manages something goes on, too. Not, if idp was not heard for a quarter of
    /// an hour.
    pub sensitive: bool,
}

/// idp as it is connected with KataLab: its name for good and the one for people.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct There {
    pub issuer: String,
    pub label: String,
}

/// How many accounts idp has let go lately, and how many of them wait.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Departures {
    pub gone: usize,
    pub held: usize,
}

/// Who says which idp it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineFrom {
    /// Nobody can, for KataLab has no address that idp could send people back to, or no
    /// key to seal the connection with.
    Nowhere,
    /// An admin, on a page.
    Page,
    /// The configuration, with a line.
    Environment,
    /// The configuration, with the settings of a client (spec 014).
    Settings,
}

/// Where the connection stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConnectionState {
    /// There is no line.
    #[default]
    Off,
    /// It is tried again and again. The reason says what hinders it, and is empty while
    /// nothing is known.
    Trying,
    /// Connected, as `name` there.
    Made,
    /// An administrator of idp has to say yes, who needs the code.
    Asking,
    /// Somebody has to do something: the trouble.
    Broken,
}

/// Why there is no connection. The page has the words for it
/// (webui/src/lib/account/connection.ts).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// The line was used, is too old, or was withdrawn; or it has no pairing key, and
    /// nobody may ask there.
    Refused,
    /// KataLab asked, and an administrator of idp said no.
    Declined,
    /// The line was made for another address.
    OtherHost,
    /// Somebody else answers in place of idp.
    NotIdp,
    /// idp does not take what KataLab says about itself.
    NotTaken,
    /// idp knows KataLab at another address.
    Elsewhere,
    /// idp does not know KataLab any more.
    Unknown,
}

/// A state with what belongs to it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Connection {
    pub state: ConnectionState,
    /// What KataLab is called at idp.
    pub name: String,
    /// Says at idp that it is this installation and no other, and the link is where.
    pub code: String,
    pub link: String,
    pub trouble: Option<Trouble>,
    /// For admins: parts of it come from outside.
    pub reason: String,
}

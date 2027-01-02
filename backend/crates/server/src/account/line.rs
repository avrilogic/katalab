//! Connects KataLab with idp by one line. The protocol is in idp-kit; this only
//! translates.

use std::net::IpAddr;
use std::sync::Arc;

use idp_kit::guard::StoreError;
use idp_kit::watch::{self, Program, Watch};
use idp_kit::{About, Accounts, Idp, KeyStore, Provider, Refusal, State, Trip, Why};
use katalab_core::account::{
    self, Change, Connection, ConnectionState, Errand, Is, Person, Problem, Roster, Standing,
    Subject, There, Trouble, Typed, Typing, Wish,
};
use katalab_core::kernel::{Doing, Error, Kind, Result, Time, async_trait, refusal};

use crate::rpcx;

/// How long after idp was heard a new sign-in counts, in seconds. The kit holds to it, and
/// this is only for the words.
const SIGN_INS_FOR: i64 = 60;

fn callback(public_url: &str) -> String {
    format!("{public_url}/auth/idp/callback")
}

/// Says whether idp can send people back to KataLab: it needs an address with TLS, or one
/// on this machine.
pub fn usable(public_url: &str) -> Result<()> {
    Ok(idp_kit::usable(&callback(public_url))?)
}

/// Of a connection.
#[derive(Clone, Debug, Default)]
pub struct Settings {
    /// The line, empty if somebody pastes it later.
    pub text: String,
    /// KataLab's own address.
    pub public_url: String,
    pub version: String,
    /// What people call idp; empty: its host.
    pub label: String,
}

/// Keep what the kit has to remember: the connection, and what it has heard. **The first
/// one holds the private key of this KataLab.**
pub struct Stores<C, W> {
    pub connection: C,
    pub watch: W,
}

/// Hears of whoever idp has deleted for good.
pub type Gone = Arc<dyn Fn(Subject) -> Doing<Result<()>> + Send + Sync>;

/// Implements [`account::Line`]. The connection lives until this is dropped.
pub struct Line {
    idp: Arc<Idp>,
    watch: Arc<Watch>,
    /// The one of the configuration, or empty.
    line: String,
    label: String,
}

/// Goes on with what is kept, or begins with the line. It does not wait for idp. From then
/// on a sign-in counts only if idp has announced it, and whoever is signed out there is out
/// here. `gone` hears of whoever idp has deleted for good, again and again until it returns
/// no error; perhaps before this returns.
pub async fn open<C: KeyStore, W: KeyStore>(
    settings: Settings,
    stores: Stores<C, W>,
    roster: Roster,
    gone: Gone,
) -> Result<Arc<Line>> {
    let about = About {
        redirect: callback(&settings.public_url),
        after_logout: None,
        backchannel_logout: None,
        name: None,
        software: "katalab".into(),
        version: settings.version,
        accounts: vec![Accounts::Link, Accounts::Keep, Accounts::ChangeHere],
    };
    let line = Some(settings.text.as_str()).filter(|line| !line.is_empty());
    let idp = Arc::new(Idp::open(line, about, stores.connection, Arc::new(log)).await?);
    let says = Says {
        idp: idp.clone(),
        roster,
        gone,
    };
    let watch = Watch::with(&idp, says, stores.watch, Arc::new(log)).await?;
    Ok(Arc::new(Line {
        idp,
        watch: Arc::new(watch),
        line: settings.text,
        label: settings.label,
    }))
}

/// What the kit has to say.
pub(crate) fn log(line: idp_kit::Line) {
    match line.trouble {
        true => tracing::warn!("{}", line.text),
        false => tracing::info!("{}", line.text),
    }
}

/// What the kit asks KataLab for when the two compare.
struct Says {
    idp: Arc<Idp>,
    roster: Roster,
    gone: Gone,
}

impl Says {
    fn issuer(&self) -> Result<String, StoreError> {
        let kit = self.idp.provider().ok_or("KataLab is not connected")?;
        Ok(kit.issuer().to_owned())
    }
}

/// Errors of the kernel are none of the standard library's.
fn why(e: Error) -> StoreError {
    e.to_string().into()
}

impl Program for Says {
    async fn accounts(&self) -> Result<Option<Vec<String>>, StoreError> {
        let all = self.roster.linked(&self.issuer()?).await;
        all.map(Some).map_err(why)
    }

    async fn administrators(&self) -> Result<Option<Vec<String>>, StoreError> {
        let those = self.roster.administrators(&self.issuer()?).await;
        those.map(Some).map_err(why)
    }

    async fn kept_here(&self) -> Result<Option<u64>, StoreError> {
        self.roster.kept_here().await.map(Some).map_err(why)
    }

    async fn gone(&self, sub: &str) -> Result<Option<()>, StoreError> {
        let who = Subject {
            issuer: self.issuer()?,
            sub: sub.to_owned(),
        };
        (self.gone)(who).await.map(Some).map_err(why)
    }
}

/// Logs the reason, which is not for the page: parts of it come from outside.
fn problem(r: Refusal) -> Error {
    tracing::warn!(kind = ?r.kind, reason = r.reason, "idp");
    use idp_kit::Kind;
    let problem = match r.kind {
        Kind::Cancelled => Problem::Cancelled,
        Kind::Unavailable => Problem::Offline,
        // `change_password` answers `Weak` itself, and nobody asks for more than a sign-in.
        Kind::Invalid | Kind::Weak | Kind::NotEnough => Problem::Refused,
        Kind::SomebodyElse => Problem::SomebodyElse,
        Kind::Unconfirmed => Problem::Unconfirmed,
        Kind::NotAllowed => Problem::NotAllowed,
        Kind::Wrong => Problem::Wrong,
        Kind::SlowDown => Problem::SlowDown,
        Kind::NoSession => Problem::NoSession,
    };
    problem.into()
}

fn connection(state: State) -> Connection {
    let new = |state| Connection {
        state,
        ..Connection::default()
    };
    match state {
        State::Off => new(ConnectionState::Off),
        State::Connecting(why) => Connection {
            reason: why.unwrap_or_default(),
            ..new(ConnectionState::Trying)
        },
        State::Asking { code, link } => Connection {
            code,
            link,
            ..new(ConnectionState::Asking)
        },
        State::Connected(name) => Connection {
            name,
            ..new(ConnectionState::Made)
        },
        State::Trouble(t) => Connection {
            trouble: match t.why {
                Why::Refused => Some(Trouble::Refused),
                Why::Declined => Some(Trouble::Declined),
                Why::OtherHost => Some(Trouble::OtherHost),
                Why::NotIdp => Some(Trouble::NotIdp),
                Why::Settings => Some(Trouble::NotTaken),
                Why::Elsewhere => Some(Trouble::Elsewhere),
                Why::Unknown => Some(Trouble::Unknown),
                _ => None, // what a newer kit may know: the reason says it
            },
            reason: t.reason,
            ..new(ConnectionState::Broken)
        },
        _ => new(ConnectionState::Trying),
    }
}

fn wish(e: &Errand) -> idp_kit::Wish {
    match e.wish {
        Wish::SignIn => idp_kit::Wish::SignIn,
        Wish::SignUp => idp_kit::Wish::SignUp,
        // Whoever sits here now, not whoever signed in there last week.
        Wish::Link => idp_kit::Wish::Again,
        Wish::Move => {
            let m = e.moving.clone().unwrap_or_default();
            idp_kit::Wish::Move(idp_kit::Moving {
                email: known(m.email),
                name: known(m.name),
                hash: known(m.password_hash).map(Into::into),
                administrative: m.administrative,
            })
        }
        Wish::TakeBack => idp_kit::Wish::Separate {
            subject: e.sub.clone(),
        },
    }
}

/// Empty: not known.
fn known(text: String) -> Option<String> {
    Some(text).filter(|t| !t.is_empty())
}

/// Where the browser of somebody is, whose password goes to idp: it wants to know.
fn from(address: &str) -> Result<IpAddr> {
    address.parse().map_err(|_| {
        problem(Refusal {
            kind: idp_kit::Kind::Invalid,
            reason: "the address of the browser is missing".into(),
            tell: None,
        })
    })
}

fn standing(s: watch::Standing) -> Standing {
    Standing {
        is: match s {
            watch::Standing::Goes { .. } => Is::Goes,
            watch::Standing::Rests => Is::Rests,
            watch::Standing::Over => Is::Over,
            watch::Standing::Closed => Is::Closed,
        },
        sensitive: s.sensitive(),
    }
}

impl Line {
    /// The connection itself, for what else goes over it.
    pub fn idp(&self) -> &Arc<Idp> {
        &self.idp
    }

    fn kit(&self) -> Result<Arc<Provider>> {
        Ok(self.idp.provider().ok_or(Problem::Offline)?)
    }

    /// Waits until idp has told KataLab itself who signed in. Only then its session
    /// counts.
    async fn confirmed(&self, trip: &Trip, who: idp_kit::Person) -> Result<Person> {
        self.watch.confirm(trip, &who).await.map_err(problem)?;
        Ok(Person {
            subject: Subject {
                issuer: who.issuer,
                sub: who.subject,
            },
            email: who.email.unwrap_or_default(),
            name: who.name.unwrap_or_default(),
            sid: who.session,
            agreed: who.purpose.map(|p| match p {
                idp_kit::Purpose::Move => Wish::Move,
                idp_kit::Purpose::Separate => Wish::TakeBack,
            }),
        })
    }

    /// KataLab never was connected, so there is nobody to ask: whoever has a connection
    /// has it from the time when a client was configured by hand.
    fn never(&self) -> bool {
        let state = self.watch.state();
        !state.connected && state.fresh_at.is_none()
    }
}

const GOES: Standing = Standing {
    is: Is::Goes,
    sensitive: true,
};

#[async_trait]
impl account::Line for Line {
    fn state(&self) -> Connection {
        connection(self.idp.state())
    }

    fn there(&self) -> Option<There> {
        let issuer = self.idp.provider()?.issuer().to_owned();
        let label = match self.label.as_str() {
            "" => issuer.split_once("://").map_or("", |(_, host)| host),
            own => own,
        };
        Some(There {
            label: label.to_owned(),
            issuer,
        })
    }

    async fn connect(&self, line: &str) -> Result<Connection> {
        match self.idp.connect(line).await {
            Ok(state) => Ok(connection(state)),
            // It says which part is wrong, and never what stands there.
            Err(e) if e.line().is_some() => Err(refusal(Kind::Invalid, e.to_string())),
            Err(e) => Err(e.into()),
        }
    }

    async fn try_again(&self) -> Result<Connection> {
        self.connect(&self.line).await
    }

    async fn begin(&self, e: &Errand) -> Result<(String, String)> {
        let begun = self.kit()?.begin(wish(e)).await;
        let (address, trip) = begun.map_err(problem)?;
        Ok((address, serde_json::to_string(&trip)?))
    }

    async fn finish(&self, trip: &str, answer: &str) -> Result<Person> {
        let kit = self.kit()?;
        let trip: Trip = serde_json::from_str(trip)?;
        let who = kit.finish(&trip, answer).await.map_err(problem)?;
        self.confirmed(&trip, who).await
    }

    async fn sign_in(&self, t: &Typing) -> Result<Typed> {
        let kit = self.kit()?;
        let typed = kit.sign_in_here(idp_kit::Typing {
            address: t.email.clone(),
            password: t.password.as_str().into(),
            from: from(&t.address)?,
            user_agent: known(t.agent.clone()),
        });
        match typed.await.map_err(problem)? {
            idp_kit::Typed::Person { trip, person } => {
                Ok(Typed::Who(self.confirmed(&trip, person).await?))
            }
            idp_kit::Typed::Browser { address, trip } => Ok(Typed::Elsewhere {
                address,
                trip: serde_json::to_string(&trip)?,
            }),
        }
    }

    async fn change_password(&self, c: &Change) -> Result<Option<String>> {
        let kit = self.kit()?;
        let done = kit.change_password(idp_kit::Change {
            session: c.sid.clone(),
            current: c.current.as_str().into(),
            new: c.next.as_str().into(),
            from: from(&c.address)?,
        });
        match done.await {
            Ok(idp_kit::Changed::Done) => Ok(None),
            Ok(idp_kit::Changed::There(address)) => Ok(Some(address)),
            Err(r) if r.kind == idp_kit::Kind::Weak => {
                let own = || "This password is too easy to guess.".to_owned();
                Err(refusal(Kind::Invalid, r.tell.unwrap_or_else(own)))
            }
            Err(r) => Err(problem(r)),
        }
    }

    async fn session(&self, sid: &str) -> Standing {
        standing(self.watch.session(sid).await)
    }

    async fn account(&self, sub: &str) -> Standing {
        match self.never() {
            true => GOES,
            false => standing(self.watch.account(sub).await),
        }
    }

    async fn session_ends(&self, sid: &str) -> Standing {
        standing(self.watch.session_ends(sid).await)
    }

    async fn account_ends(&self, sub: &str) -> Standing {
        if self.never() {
            std::future::pending::<()>().await;
        }
        standing(self.watch.account_ends(sub).await)
    }

    /// An address that is not confirmed is none.
    fn shown(&self, sub: &str) -> Option<(String, String)> {
        let c = self.watch.claims(sub)?;
        let email = c.email.filter(|_| c.email_verified);
        Some((email.unwrap_or_default(), c.name.unwrap_or_default()))
    }

    fn heard(&self) -> bool {
        let state = self.watch.state();
        let now = Time::now_utc().unix_timestamp();
        state.connected && state.fresh_at.is_some_and(|at| now - at <= SIGN_INS_FOR)
    }

    /// If that cannot be written, idp ends it by itself one day.
    async fn forget(&self, sid: &str) {
        let (watch, sid) = (self.watch.clone(), sid.to_owned());
        let done = rpcx::whole(async move { Ok(watch.forget(&sid).await?) });
        if let Err(e) = done.await {
            tracing::warn!(err = %e, "a session at idp goes on, though it has ended here");
        }
    }

    /// The two compare within a second or two.
    fn changed(&self) {
        self.watch.changed();
    }
}

#[cfg(test)]
mod tests;

//! To idp and back, over a connection by a line (docu/architecture.md, "Connected by one
//! line"). A client that is configured by hand goes the way of `idp.rs` instead.

use super::rules::*;
use super::signing_in::{Outcome, many_failed, wrong_password};
use super::*;
use crate::kernel::{Duration, Error, Kind, Result, Time, refusal};

/// How long a sign-in counts for who has no password here.
const LATELY: Duration = Duration::minutes(15);

/// The trip of a way that is over.
const NO_TRIP: &str = "{}";

impl Way {
    /// One that gets its token and its end once it is stored.
    pub(super) fn to(wish: Wish, next: &str) -> Way {
        Way {
            token_hash: Vec::new(),
            wish,
            account_id: None,
            session_hash: None,
            next: next.into(),
            trip: String::new(),
            person: None,
            expires_at: Time::UNIX_EPOCH,
        }
    }
}

pub(super) fn no_idp() -> Error {
    refusal(
        Kind::Precondition,
        "KataLab is not connected with an identity service",
    )
}

fn judge_opening(email: &str, taken: bool, registration: bool) -> Opening {
    if email.is_empty() {
        Opening::NoAddress
    } else if taken {
        Opening::Taken
    } else if !registration {
        Opening::Closed
    } else {
        Opening::Allowed
    }
}

/// What is known here about somebody who came back.
#[derive(Clone, Copy, Debug, Default)]
struct Facts {
    /// An account here is connected with them.
    linked: bool,
    /// It is the one that began this.
    mine: bool,
    /// The one that began this is connected with somebody else.
    other: bool,
    /// They may open an account.
    may_open: bool,
    /// They said yes there to what they went for.
    agreed: bool,
}

/// What follows from coming back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// Sign in to the connected account.
    Enter,
    /// Open an account, connect it, sign in.
    Open,
    /// A newcomer: the page asks.
    Ask,
    /// Connect.
    Link,
    /// Is connected already, which is fine.
    Nothing,
    /// Hand the account over.
    Move,
    /// Ask for a password for here.
    TakeBack,
    Refuse(Problem),
}

/// The one rule for everybody who comes back. It never looks at the address: the same
/// address is not the same person.
fn judge(w: Wish, f: Facts) -> Step {
    match w {
        Wish::TakeBack if !f.mine => Step::Refuse(Problem::SomebodyElse),
        Wish::TakeBack | Wish::Move if !f.agreed => Step::Refuse(Problem::Refused),
        Wish::TakeBack => Step::TakeBack,
        Wish::Move | Wish::Link if f.linked && !f.mine => Step::Refuse(Problem::Taken),
        Wish::Move | Wish::Link if f.other => Step::Refuse(Problem::Already),
        Wish::Move => Step::Move,
        Wish::Link if f.mine => Step::Nothing,
        Wish::Link => Step::Link,
        Wish::SignIn | Wish::SignUp if f.linked => Step::Enter,
        Wish::SignUp if f.may_open => Step::Open,
        Wish::SignIn | Wish::SignUp => Step::Ask,
    }
}

impl Service {
    /// Asks somebody who is signed in for the password again, before something that a stolen
    /// session must not do. Without a password here they have to have signed in lately.
    pub(super) async fn ask_again(&self, c: &Caller, password: &str, client: &str) -> Result<()> {
        let a = &c.account;
        if a.password_hash.is_empty() {
            return match (self.now)() - c.since < LATELY {
                true => Ok(()),
                false => Err(refusal(
                    Kind::Precondition,
                    "sign out and in again first; after that you have 15 minutes",
                )),
            };
        }
        let key = format!("{} {client}", a.email);
        if self.throttle.blocked(&key, (self.now)()) {
            return Err(many_failed());
        }
        let right = self.secrets.verify_password(&a.password_hash, password);
        if !right.await {
            self.throttle.failed(&key, (self.now)());
            return Err(refusal(Kind::Invalid, "the password is wrong"));
        }
        self.throttle.succeeded(&key);
        Ok(())
    }

    /// Starts signing in, or up, at idp. It returns where the browser goes and the token of
    /// the way, for a cookie.
    pub async fn begin_way(
        &self,
        sign_up: bool,
        next: &str,
        client: &str,
    ) -> Result<(String, String)> {
        let wish = match sign_up {
            true => Wish::SignUp,
            false => Wish::SignIn,
        };
        self.begin(Way::to(wish, next), "", None, client).await
    }

    /// Starts connecting an account that stays here. It asks for the password again: a stolen
    /// session must not open a second door.
    pub async fn begin_link(
        &self,
        c: &Caller,
        password: &str,
        client: &str,
    ) -> Result<(String, String)> {
        if self.connected().is_none() {
            return Err(no_idp());
        }
        c.account.passing()?;
        if !c.account.idp.is_nobody() {
            return Err(Why::IdpConnected.refusal());
        }
        self.ask_again(c, password, client).await?;
        let w = self.way_of(c, Wish::Link, "/account?done=connected");
        self.begin(w, "", None, client).await
    }

    /// A way of somebody who is signed in.
    pub(super) fn way_of(&self, c: &Caller, wish: Wish, next: &str) -> Way {
        Way {
            account_id: Some(c.account.id),
            session_hash: Some(self.secrets.hash_token(&c.token)),
            ..Way::to(wish, next)
        }
    }

    /// `sub` and `moving` are those of the [`Errand`].
    pub(super) async fn begin(
        &self,
        mut w: Way,
        sub: &str,
        moving: Option<Moving>,
        client: &str,
    ) -> Result<(String, String)> {
        let Some((line, there)) = self.connected() else {
            return Err(no_idp());
        };
        if !self.begun.take(client, (self.now)()) {
            return Err(refusal(
                Kind::Exhausted,
                "too many sign-ins were begun from here; try again in a few minutes",
            ));
        }
        let errand = Errand {
            wish: w.wish,
            sub: sub.into(),
            moving,
        };
        let (address, trip) =
            line.begin(&errand)
                .await
                .map_err(|e| match e.cause::<Problem>() {
                    Some(Problem::NotAllowed) => refusal(
                        Kind::Precondition,
                        format!(
                            "{} does not offer this to KataLab; ask whoever looks after it",
                            there.label
                        ),
                    ),
                    Some(_) => refusal(
                        Kind::Unavailable,
                        format!("{} does not answer; try again later", there.label),
                    ),
                    None => e,
                })?;
        w.trip = trip;
        Ok((address, self.keep(w).await?))
    }

    /// Stores a way under a new token, which it returns.
    pub(super) async fn keep(&self, mut w: Way) -> Result<String> {
        let (token, now) = (self.secrets.new_token(), (self.now)());
        w.token_hash = self.secrets.hash_token(&token);
        w.expires_at = now + WAY_LENGTH;
        self.store.keep_way(&w, now).await?;
        Ok(token)
    }

    /// Forgets a way that has led somewhere.
    pub(super) async fn done_with(&self, w: &Way) -> Result<()> {
        found(self.store.take_way(&w.token_hash, (self.now)()).await)?;
        Ok(())
    }

    /// Takes in a browser that comes back from idp: `token` is the cookie of its way,
    /// `session` the one of its session, if there is one, and `answer` the query it brings.
    ///
    /// The arrival counts also after an error: its wish and its next say which page has to
    /// show it. Nobody may drop this halfway, or idp keeps a session on which nothing hangs.
    pub async fn arrive(&self, token: &str, session: &str, answer: &str) -> (Arrival, Result<()>) {
        let mut end = Arrival::default();
        let mut came = self.came_back(token, session, answer, &mut end).await;
        if let Err(e) = &came
            && let Some(problem) = e.cause::<Problem>()
        {
            end.problem = Some(*problem);
            came = Ok(());
        }
        (end, came)
    }

    async fn came_back(
        &self,
        token: &str,
        session: &str,
        answer: &str,
        end: &mut Arrival,
    ) -> Result<()> {
        let hash = self.secrets.hash_token(token);
        let w = found(self.store.take_way(&hash, (self.now)()).await)?;
        let (w, line) = match (w, &self.line) {
            (Some(w), Some(line)) if w.person.is_none() => (w, line),
            _ => {
                end.wish = Some(Wish::SignIn);
                return Err(Problem::Interrupted.into());
            }
        };
        end.wish = Some(w.wish);
        end.next = w.next.clone();
        let who = line.finish(&w.trip, answer).await?;
        let session = self.secrets.hash_token(session);
        self.arrived(w, who, &session, end).await
    }

    /// Finds the session that somebody began this way with. It has to be the one of the
    /// browser that came back: a link that somebody else sent leads nowhere.
    async fn began(&self, w: &Way, session: &[u8]) -> Result<Visit> {
        if w.session_hash.as_deref() != Some(session) {
            return Err(Problem::SignedOut.into());
        }
        match self.visit(session).await {
            Ok((v, _)) if Some(v.account.id) == w.account_id => Ok(v),
            Err(e) if e.kind().is_none() => Err(e),
            _ => Err(Problem::SignedOut.into()), // it may have ended while they were away
        }
    }

    /// Writes into `end` what came of it. A [`Problem`] is an error here.
    pub(super) async fn arrived(
        &self,
        w: Way,
        who: Person,
        session: &[u8],
        end: &mut Arrival,
    ) -> Result<()> {
        // One session of idp's begins with each way there. Unless one hangs on it here, it
        // shall not go on.
        let sid = who.sid.clone();
        let hangs = self.settle(w, who, session, end).await;
        if !matches!(hangs, Ok(true)) {
            self.forget(&[sid]).await;
        }
        hangs.map(drop)
    }

    /// Returns whether something here hangs on the session at idp from now on.
    async fn settle(
        &self,
        mut w: Way,
        mut who: Person,
        session: &[u8],
        end: &mut Arrival,
    ) -> Result<bool> {
        who.email = clean_email(&who.email).unwrap_or_default();
        let here = found(self.store.by_idp(&who.subject).await)?;
        let mut f = Facts {
            linked: here.is_some(),
            mine: here.as_ref().is_some_and(|a| Some(a.id) == w.account_id),
            agreed: who.agreed == Some(w.wish),
            ..Facts::default()
        };
        let visit = match w.wish.signed_in() {
            true => Some(self.began(&w, session).await?),
            false => None,
        };
        match &visit {
            Some(v) => f.other = !f.linked && !v.account.idp.is_nobody(),
            None => f.may_open = !f.linked && self.opening(&who).await? == Opening::Allowed,
        }

        match (judge(w.wish, f), here, visit) {
            (Step::Enter, Some(mut here), _) => {
                let now = here.called_as(&who.email, &who.name);
                if !here.kept_by.is_empty() && now != here {
                    self.store.call_as(&now).await?;
                    here = now;
                }
                let (a, token) = self.start(here, &who.sid).await?;
                (end.account, end.session) = (Some(a), token);
                Ok(true)
            }
            (Step::Open, ..) => {
                let (a, token) = self.open(&who).await?;
                (end.account, end.session) = (Some(a), token);
                Ok(true)
            }
            (Step::Ask, ..) => {
                (w.person, w.trip) = (Some(who), NO_TRIP.into());
                end.newcomer = self.keep(w).await?;
                Ok(true)
            }
            (Step::Link, _, Some(v)) => {
                let linked = self.store.link_idp(v.account.id, &who.subject, None);
                linked.await.map_err(taken)?;
                self.changed();
                let provider = self.called(&who.subject);
                self.tell(What::Connected, &v.account, &provider).await;
                Ok(false)
            }
            (Step::Move, _, Some(v)) => {
                let moved = self.store.hand_over(v.account.id, &who, session);
                let mut ended = moved.await.map_err(taken)?;
                ended.push(v.sid);
                self.forget(&ended).await;
                self.changed();
                Ok(true)
            }
            (Step::TakeBack, ..) => {
                (w.person, w.trip) = (Some(who), NO_TRIP.into());
                end.take_back = self.keep(w).await?;
                Ok(false)
            }
            (Step::Refuse(problem), ..) => Err(problem.into()),
            // The rest cannot be: who enters is known here, who connects is signed in.
            (Step::Nothing | Step::Enter | Step::Link | Step::Move, ..) => Ok(false),
        }
    }

    /// Says whether `who` may open an account. Only accounts that are kept here count: at idp
    /// two people can swap their addresses.
    async fn opening(&self, who: &Person) -> Result<Opening> {
        let taken = !who.email.is_empty() && kept_here(&self.with(&who.email).await?).is_some();
        Ok(judge_opening(&who.email, taken, self.options.registration))
    }

    /// Makes an account for `who`, signed in. idp keeps it from its first moment: they never
    /// had a password here, and need none.
    async fn open(&self, who: &Person) -> Result<(Account, String)> {
        match self.opening(who).await? {
            Opening::Allowed => {}
            Opening::Taken => {
                return Err(refusal(
                    Kind::Exists,
                    format!(
                        "there is already an account for {}; connect it instead",
                        who.email
                    ),
                ));
            }
            Opening::NoAddress => {
                return Err(refusal(
                    Kind::Precondition,
                    "an account needs an e-mail address that is confirmed",
                ));
            }
            Opening::Closed => return Err(Why::Closed.refusal()),
        }
        let a = Account {
            idp: who.subject.clone(),
            kept_by: who.subject.issuer.clone(),
            ..self.new_account(who.email.clone(), proposed_name(&who.name, &who.email))
        };
        let token = self.secrets.new_token();
        let session = self.session(&a, &token, &who.sid);
        self.store.join(&a, &session).await?;
        self.changed();
        self.tell(What::Opened, &a, "").await;
        Ok((a, token))
    }

    /// Finds the way that waits for an answer, and who has to give it.
    async fn waiting(&self, token: &str) -> Result<(Way, Person)> {
        let hash = self.secrets.hash_token(token);
        found(self.store.way_by_token(&hash, (self.now)()).await)?
            .filter(|w| self.line.is_some() && !w.wish.signed_in())
            .and_then(|mut w| w.person.take().map(|who| (w, who)))
            .ok_or_else(|| refusal(Kind::NotFound, "this has expired; begin signing in again"))
    }

    /// Says who came back from idp, is connected with no account here, and is asked what to
    /// do.
    pub async fn newcomer(&self, token: &str) -> Result<(Person, Opening)> {
        let (_, mut who) = self.waiting(token).await?;
        who.name = proposed_name(&who.name, &who.email);
        let opening = self.opening(&who).await?;
        Ok((who, opening))
    }

    /// Opens an account for a newcomer. It returns the session's token and the path to go to.
    pub async fn join_as_newcomer(&self, token: &str) -> Result<(Account, String, String)> {
        let (w, who) = self.waiting(token).await?;
        let (a, session) = self.open(&who).await?;
        self.done_with(&w).await?;
        Ok((a, session, w.next))
    }

    /// Connects a newcomer with the account they have here, whose password they know. Wrong
    /// ones count like at every sign-in. It returns the session's token and the path to go to.
    pub async fn link_newcomer(
        &self,
        token: &str,
        email: &str,
        password: &str,
        client: &str,
    ) -> Result<(Account, String, String)> {
        let (w, who) = self.waiting(token).await?;
        let t = Typing {
            email: email.into(),
            password: password.into(),
            client: client.into(),
            ..Typing::default()
        }
        .clean();
        let mut a = match self.typed(&t).await? {
            Outcome::Right(a) => *a,
            Outcome::Wrong => return Err(wrong_password()),
            Outcome::Unknown => {
                self.unknown(&t).await;
                return Err(wrong_password());
            }
        };
        a.passing()?;
        let session = self.secrets.new_token();
        let s = self.session(&a, &session, &who.sid);
        let linked = self.store.link_idp(a.id, &who.subject, Some(&s)).await;
        linked.map_err(|e| match e.is(Kind::Exists) {
            true => refusal(
                Kind::Exists,
                "this account is connected with somebody else; sign in with your password and disconnect it first",
            ),
            false => e,
        })?;
        a.idp = who.subject;
        self.changed();
        self.tell(What::Connected, &a, &self.called(&a.idp)).await;
        self.done_with(&w).await?;
        Ok((a, session, w.next))
    }
}

/// The store says that one of the two is connected with somebody else.
fn taken(e: Error) -> Error {
    match e.is(Kind::Exists) {
        true => Problem::Taken.into(),
        false => e,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What follows from coming back from idp: the one rule, and it never looks at an
    /// address.
    #[test]
    fn what_follows_from_coming_back() {
        const NO: Facts = Facts {
            linked: false,
            mine: false,
            other: false,
            may_open: false,
            agreed: false,
        };
        const LINKED: Facts = Facts { linked: true, ..NO };
        const MAY_OPEN: Facts = Facts {
            may_open: true,
            ..NO
        };
        const AGREED: Facts = Facts { agreed: true, ..NO };
        const OTHER: Facts = Facts { other: true, ..NO };
        const MINE: Facts = Facts {
            linked: true,
            mine: true,
            ..AGREED
        };
        const SILENT: Facts = Facts {
            agreed: false,
            ..MINE
        };
        const STRANGER: Facts = Facts {
            linked: true,
            ..AGREED
        };
        for (wish, f, want) in [
            (Wish::SignIn, LINKED, Step::Enter),
            (Wish::SignUp, LINKED, Step::Enter),
            (Wish::SignIn, NO, Step::Ask),
            (Wish::SignIn, MAY_OPEN, Step::Ask), // they may have an account here
            (Wish::SignUp, MAY_OPEN, Step::Open),
            (Wish::SignUp, NO, Step::Ask),
            (Wish::Link, NO, Step::Link),
            (Wish::Link, MINE, Step::Nothing),
            (Wish::Link, STRANGER, Step::Refuse(Problem::Taken)),
            (Wish::Link, OTHER, Step::Refuse(Problem::Already)),
            (Wish::Move, AGREED, Step::Move),
            (Wish::Move, MINE, Step::Move),
            // Signed in there, but nobody said yes.
            (Wish::Move, NO, Step::Refuse(Problem::Refused)),
            (Wish::Move, SILENT, Step::Refuse(Problem::Refused)),
            (Wish::Move, STRANGER, Step::Refuse(Problem::Taken)),
            (
                Wish::Move,
                Facts {
                    other: true,
                    ..AGREED
                },
                Step::Refuse(Problem::Already),
            ),
            (Wish::TakeBack, MINE, Step::TakeBack),
            (Wish::TakeBack, SILENT, Step::Refuse(Problem::Refused)),
            (
                Wish::TakeBack,
                STRANGER,
                Step::Refuse(Problem::SomebodyElse),
            ),
            (Wish::TakeBack, AGREED, Step::Refuse(Problem::SomebodyElse)),
        ] {
            assert_eq!(judge(wish, f), want, "{wish:?} with {f:?}");
        }
    }

    #[test]
    fn who_may_open_an_account() {
        for (email, taken, registration, want) in [
            ("a@example.test", false, true, Opening::Allowed),
            ("a@example.test", true, true, Opening::Taken),
            ("a@example.test", true, false, Opening::Taken),
            ("a@example.test", false, false, Opening::Closed),
            ("", false, true, Opening::NoAddress),
        ] {
            let got = judge_opening(email, taken, registration);
            assert_eq!(
                got, want,
                "{email:?}, taken {taken}, registration {registration}"
            );
        }
    }
}

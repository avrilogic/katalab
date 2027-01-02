//! Accounts that an admin makes, signing in and out, and changing the password.

use super::rules::*;
use super::*;
use crate::kernel::{Actor, Error, Kind, Result, refusal};

/// What came of something that somebody typed, as far as accounts are concerned that are
/// kept here.
pub(super) enum Outcome {
    Right(Box<Account>),
    Wrong,
    /// No account here has the address.
    Unknown,
}

pub(super) fn wrong_password() -> Error {
    refusal(Kind::Unauthenticated, "e-mail or password is wrong")
}

fn wrong_or_away(idp: &str) -> Error {
    refusal(
        Kind::Unauthenticated,
        format!(
            "e-mail or password is wrong, or {idp} keeps this account and does not answer; then try again later"
        ),
    )
}

pub(super) fn many_failed() -> Error {
    refusal(
        Kind::Exhausted,
        "too many failed sign-ins; try again in a few minutes",
    )
}

impl Typing {
    /// The same with the e-mail address as it is stored.
    pub(super) fn clean(&self) -> Typing {
        Typing {
            email: lower(self.email.trim()),
            ..self.clone()
        }
    }

    fn key(&self) -> String {
        format!("{} {}", self.email, self.client)
    }
}

impl Service {
    /// An account that is new now.
    pub(super) fn new_account(&self, email: String, name: String) -> Account {
        Account {
            id: (self.new_id)(),
            email,
            name,
            password_hash: String::new(),
            google_sub: String::new(),
            idp: Subject::default(),
            kept_by: String::new(),
            admin: false,
            created_at: (self.now)(),
            ends_at: None,
            held_at: None,
        }
    }

    /// Adds an account and returns its first password. The command line uses it for the
    /// first admin, and for one that ends by itself after a while: "24h"; empty is for
    /// good.
    pub async fn create(
        &self,
        email: &str,
        name: &str,
        admin: bool,
        lasts: &str,
    ) -> Result<(Account, String)> {
        let mut a = self.new_account(clean_email(email)?, clean_name(name)?);
        a.admin = admin;
        if !lasts.is_empty() {
            a.ends_at = Some(a.created_at + length(lasts)?);
        }
        let password = self.secrets.new_password();
        a.password_hash = self.secrets.hash_password(&password).await;
        self.store.insert(&a).await?;
        Ok((a, password))
    }

    /// [`Service::create`] for a signed-in admin.
    pub async fn create_by(
        &self,
        actor: &Actor,
        email: &str,
        name: &str,
        admin: bool,
    ) -> Result<(Account, String)> {
        actor.manages()?;
        self.create(email, name, admin, "").await
    }

    /// Every account, for an admin. Those that idp keeps are called as there.
    pub async fn list(&self, actor: &Actor) -> Result<Vec<Account>> {
        actor.manages()?;
        let all = self.store.list().await?;
        Ok(all.into_iter().map(|a| self.as_there(a)).collect())
    }

    /// Checks what somebody typed. If no account that is kept here has the address, idp is
    /// asked, if KataLab is connected with it. The password of an account here never goes
    /// there because of a typing mistake. Nothing says what was wrong.
    pub async fn sign_in(&self, t: &Typing, next: &str) -> Result<SignInEnd> {
        let t = t.clean();
        match self.typed(&t).await? {
            Outcome::Right(a) => {
                let (a, session) = self.start(*a, "").await?;
                let arrival = Arrival {
                    next: next.into(),
                    session,
                    account: Some(a),
                    ..Arrival::default()
                };
                Ok(SignInEnd {
                    arrival,
                    ..SignInEnd::default()
                })
            }
            Outcome::Wrong => Err(self.wrong_words()),
            Outcome::Unknown => self.typed_there(&t, next).await,
        }
    }

    /// Asks idp.
    async fn typed_there(&self, t: &Typing, next: &str) -> Result<SignInEnd> {
        let Some((line, there)) = self.connected() else {
            self.unknown(t).await;
            return Err(self.wrong_words());
        };
        let typed = match line.sign_in(t).await {
            Ok(typed) => typed,
            Err(e) => {
                let Some(problem) = e.cause::<Problem>() else {
                    return Err(e);
                };
                return Err(match problem {
                    Problem::NotAllowed => {
                        self.unknown(t).await;
                        self.wrong_words()
                    }
                    Problem::Wrong => {
                        self.throttle.failed(&t.key(), (self.now)());
                        self.wrong_words()
                    }
                    Problem::SlowDown => refusal(
                        Kind::Exhausted,
                        format!(
                            "too many attempts; try again later, or sign in with {}",
                            there.label
                        ),
                    ),
                    Problem::Offline => wrong_or_away(&there.label),
                    _ => refusal(
                        Kind::Unavailable,
                        format!("{} has not confirmed this sign-in; try again", there.label),
                    ),
                });
            }
        };
        let mut w = Way::to(Wish::SignIn, next);
        match typed {
            Typed::Elsewhere { address, trip } => {
                w.trip = trip;
                Ok(SignInEnd {
                    address,
                    away: self.keep(w).await?,
                    ..SignInEnd::default()
                })
            }
            Typed::Who(who) => {
                self.throttle.succeeded(&t.key());
                let mut end = SignInEnd::default();
                end.arrival.wish = Some(w.wish);
                end.arrival.next = next.into();
                self.arrived(w, who, &[], &mut end.arrival).await?;
                Ok(end)
            }
        }
    }

    /// Does not say what was wrong, and not whether idp was asked: while it does not
    /// answer, that would tell who keeps the account.
    fn wrong_words(&self) -> Error {
        match self.connected() {
            Some((line, there)) if !line.heard() => wrong_or_away(&there.label),
            _ => wrong_password(),
        }
    }

    /// The accounts with this address, without those that have ended.
    pub(super) async fn with(&self, email: &str) -> Result<Vec<Account>> {
        let mut list = self.store.by_email(email).await?;
        let now = (self.now)();
        list.retain(|a| !a.ended(now));
        Ok(list)
    }

    /// Counts an address without an account like a wrong password, and takes as long.
    pub(super) async fn unknown(&self, t: &Typing) {
        self.secrets.verify_password(&self.decoy, &t.password).await;
        self.throttle.failed(&t.key(), (self.now)());
    }

    pub(super) async fn typed(&self, t: &Typing) -> Result<Outcome> {
        if t.email.len() > MAX_EMAIL {
            return Ok(Outcome::Wrong); // no account has it, and the throttle need not remember it
        }
        let key = t.key();
        if self.throttle.blocked(&key, (self.now)()) {
            return Err(many_failed());
        }
        let same = self.with(&t.email).await?;
        let Some(a) = kept_here(&same) else {
            return Ok(Outcome::Unknown);
        };
        if a.password_hash.is_empty() {
            self.unknown(t).await; // Google opens it, and nothing else
            return Ok(Outcome::Wrong);
        }
        let right = self.secrets.verify_password(&a.password_hash, &t.password);
        if !right.await {
            self.throttle.failed(&key, (self.now)());
            return Ok(Outcome::Wrong);
        }
        self.throttle.succeeded(&key);
        Ok(Outcome::Right(Box::new(a.clone())))
    }

    /// Begins a session and returns its token. `sid` is the one at idp that it hangs on;
    /// without one, idp is asked how the account stands, if it is connected.
    pub(super) async fn start(&self, a: Account, sid: &str) -> Result<(Account, String)> {
        if sid.is_empty() {
            let how = self.stands("", &self.at_idp(&a)).await;
            how.goes_on(&self.label_of(&a.idp.issuer))
                .map_err(|e| e.because(Why::IdpSaysNo))?;
        }
        let token = self.secrets.new_token();
        self.store
            .start_session(&self.session(&a, &token, sid))
            .await?;
        Ok((a, token))
    }

    pub(super) fn session(&self, a: &Account, token: &str, sid: &str) -> Session {
        let now = (self.now)();
        let end = now + SESSION_LENGTH;
        Session {
            token_hash: self.secrets.hash_token(token),
            account_id: a.id,
            created_at: now,
            expires_at: a.ends_at.map_or(end, |at| at.min(end)),
            sid: sid.into(),
        }
    }

    /// Ends one session, whether it goes on or not.
    pub async fn sign_out(&self, token: &str) -> Result<()> {
        let session = self.secrets.hash_token(token);
        let visit = found(self.store.by_session(&session, (self.now)()).await)?;
        self.store.end_session(&session).await?;
        if let Some(v) = visit {
            self.forget(&[v.sid]).await;
        }
        Ok(())
    }

    /// Sets a new password where the account is kept, and ends every other session. If it
    /// returns an address, nothing is changed: they do it there. `from` is their network
    /// address.
    pub async fn change_password(
        &self,
        c: &Caller,
        current: &str,
        next: &str,
        from: &str,
    ) -> Result<String> {
        let a = &c.account;
        if !a.kept_by.is_empty() {
            return self.change_there(c, current, next, from).await;
        }
        if a.password_hash.is_empty() {
            return Err(refusal(
                Kind::Precondition,
                "you have no password yet; get one with \"Forgot password\" on the sign-in page",
            ));
        }
        let right = self.secrets.verify_password(&a.password_hash, current);
        if !right.await {
            return Err(refusal(Kind::Invalid, "the current password is wrong"));
        }
        check_new_password(next)?;
        let hash = self.secrets.hash_password(next).await;
        let keep = self.secrets.hash_token(&c.token);
        let ended = self.store.set_password(a.id, &hash, Some(&keep)).await?;
        self.forget(&ended).await;
        self.tell(What::PasswordChanged, a, "").await;
        Ok(String::new())
    }

    async fn change_there(
        &self,
        c: &Caller,
        current: &str,
        next: &str,
        from: &str,
    ) -> Result<String> {
        let idp = &c.idp;
        let line = match &self.line {
            Some(line) if c.connected => line,
            _ => {
                return Err(refusal(
                    Kind::Unavailable,
                    format!("{idp} keeps this password and cannot be reached; try again later"),
                ));
            }
        };
        if c.sid.is_empty() {
            return Err(refusal(
                Kind::Precondition,
                format!("sign out, then in again with {idp}: it keeps this password"),
            ));
        }
        let change = Change {
            sid: c.sid.clone(),
            current: current.into(),
            next: next.into(),
            address: from.into(),
        };
        let e = match line.change_password(&change).await {
            Ok(address) => return Ok(address.unwrap_or_default()),
            Err(e) => e,
        };
        let Some(problem) = e.cause::<Problem>() else {
            return Err(e);
        };
        let (kind, msg) = match problem {
            Problem::Wrong => (Kind::Invalid, "the current password is wrong".into()),
            Problem::SlowDown => (
                Kind::Exhausted,
                format!("too many attempts; try again later, or change it at {idp}"),
            ),
            Problem::NotAllowed => (
                Kind::Precondition,
                format!("this password can only be changed at {idp} itself"),
            ),
            Problem::NoSession => (
                Kind::Precondition,
                format!("sign out, then in again with {idp} first"),
            ),
            _ => (
                Kind::Unavailable,
                format!(
                    "{idp} did not answer, so nobody knows whether the password is changed; try to sign in with the new one"
                ),
            ),
        };
        Err(refusal(kind, msg))
    }
}

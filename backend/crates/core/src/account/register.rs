//! Accounts that people make themselves, by mail or with Google, and guests.

use super::keeper::please_sign_in;
use super::rules::*;
use super::*;
use crate::kernel::{Actor, Duration, Error, Kind, Result, Time, refusal};

const REGISTER_FOR: Duration = Duration::hours(24);
const PASSWORD_FOR: Duration = Duration::HOUR;
const UNDO_FOR: Duration = Duration::days(30);
/// How long a sign-in with Google, or a connection with the identity provider, waits for
/// its code.
pub const PROOF_LENGTH: Duration = Duration::HOUR;
/// How long a browser is remembered after its last visit.
pub const GUEST_LENGTH: Duration = Duration::days(30);

impl Link {
    /// One that gets its token and its end once it is stored.
    pub(super) fn to(purpose: Purpose, email: &str) -> Link {
        Link {
            token_hash: Vec::new(),
            purpose,
            email: email.into(),
            account: None,
            name: String::new(),
            password_hash: String::new(),
            google_sub: String::new(),
            idp: Subject::default(),
            expires_at: Time::UNIX_EPOCH,
        }
    }
}

impl Letter {
    pub(super) fn to(says: Says, to: &str) -> Letter {
        Letter {
            says,
            to: to.into(),
            link: String::new(),
            code: String::new(),
            idp: String::new(),
        }
    }
}

fn bad_link() -> Error {
    refusal(Kind::NotFound, "this link is too old or was used already")
}

pub(super) fn wrong_code() -> Error {
    refusal(Kind::Invalid, "this code is wrong or too old")
}

impl Service {
    async fn send(&self, l: Letter) -> Result<()> {
        let Some(mailer) = &self.mailer else {
            return Err(Why::NoMail.refusal());
        };
        mailer
            .send(&l)
            .await
            .map_err(|e| Why::MailFailed(e.to_string()).refusal())
    }

    /// Checks the limits before anything is stored or sent.
    fn may_mail(&self, to: &str, client: &str) -> Result<()> {
        if self.mailer.is_none() {
            return Err(Why::NoMail.refusal());
        }
        let now = (self.now)();
        if !self.mails_from.take(client, now) || !self.mails_to.take(to, now) {
            return Err(Why::ManyMails.refusal());
        }
        Ok(())
    }

    /// Stores what a link stands for and returns its address. The token is behind the #, so
    /// it appears in no log.
    async fn link(&self, mut l: Link, valid: Duration, page: &str) -> Result<String> {
        let (token, now) = (self.secrets.new_token(), (self.now)());
        l.token_hash = self.secrets.hash_token(&token);
        l.expires_at = now + valid;
        self.store.put_link(&l, now).await?;
        Ok(format!("{}{page}#{token}", self.options.url))
    }

    /// Returns what a link stands for; it does not work again.
    async fn take(&self, token: &str, p: Purpose) -> Result<Link> {
        let hash = self.secrets.hash_token(token);
        found(self.store.take_link(&hash, p, (self.now)()).await)?.ok_or_else(bad_link)
    }

    /// Sends a mail with a link that makes the account. The answer is the same for an
    /// address that has one already; only the mail differs.
    pub async fn register(
        &self,
        name: &str,
        email: &str,
        password: &str,
        client: &str,
    ) -> Result<()> {
        if !self.options.registration {
            return Err(Why::Closed.refusal());
        }
        let email = clean_email(email)?;
        let name = clean_name(name)?;
        check_new_password(password)?;
        self.may_mail(&email, client)?;
        let password_hash = self.secrets.hash_password(password).await;
        // The name is not in the letter: anybody could write anything in there to anybody.
        let same = self.with(&email).await?;
        if let Some(first) = same.first() {
            let idp = match kept_here(&same) {
                Some(_) => String::new(),
                None => self.label_of(&first.kept_by),
            };
            return self
                .send(Letter {
                    link: format!("{}/login", self.options.url),
                    idp,
                    ..Letter::to(Says::AccountExists, &email)
                })
                .await;
        }
        let l = Link {
            name,
            password_hash,
            ..Link::to(Purpose::Registering, &email)
        };
        let link = self.link(l, REGISTER_FOR, "/confirm").await?;
        self.send(Letter {
            link,
            ..Letter::to(Says::ConfirmAddress, &email)
        })
        .await
    }

    /// Makes the account of a registration and signs in.
    pub async fn confirm(&self, token: &str) -> Result<(Account, String)> {
        let l = self.take(token, Purpose::Registering).await?;
        // Somebody with this address may have come from idp in the meantime.
        if !self.with(&l.email).await?.is_empty() {
            return Err(refusal(
                Kind::Exists,
                format!("there is already an account for {}", l.email),
            ));
        }
        let a = Account {
            password_hash: l.password_hash,
            ..self.new_account(l.email, l.name)
        };
        self.store.insert(&a).await?;
        self.tell(What::Opened, &a, "").await;
        self.start(a, "").await
    }

    /// Sends a link for a new password. An address without an account, or with one that idp
    /// keeps, gets a mail too, which says so: the answer must not tell.
    pub async fn forgot_password(&self, email: &str, client: &str) -> Result<()> {
        let email = clean_email(email)?;
        self.may_mail(&email, client)?;
        let same = self.with(&email).await?;
        let letter = if let Some(a) = kept_here(&same) {
            let l = Link {
                account: Some(a.id),
                ..Link::to(Purpose::NewPassword, &email)
            };
            Letter {
                link: self.link(l, PASSWORD_FOR, "/password").await?,
                ..Letter::to(Says::ChoosePassword, &email)
            }
        } else if let Some(there) = same.first() {
            Letter {
                link: there.kept_by.clone(),
                idp: self.label_of(&there.kept_by),
                ..Letter::to(Says::PasswordElsewhere, &email)
            }
        } else {
            Letter {
                link: self.options.url.clone(),
                ..Letter::to(Says::NoAccount, &email)
            }
        };
        self.send(letter).await
    }

    /// Sets a new password with a link, ends every session and signs in.
    pub async fn reset_password(&self, token: &str, password: &str) -> Result<(Account, String)> {
        // First, so that a password that is too short does not use up the link.
        check_new_password(password)?;
        let l = self.take(token, Purpose::NewPassword).await?;
        let same = self.with(&l.email).await?;
        // Deleted in the meantime, or moved to idp.
        let a = kept_here(&same).ok_or_else(bad_link)?.clone();
        let hash = self.secrets.hash_password(password).await;
        let ended = self.store.set_password(a.id, &hash, None).await?;
        self.forget(&ended).await;
        let what = match a.password_hash.is_empty() {
            true => What::PasswordSet,
            false => What::PasswordChanged,
        };
        self.tell(what, &a, "").await;
        self.start(a, "").await
    }

    /// Returns where to send the browser.
    pub async fn begin_google(&self) -> Result<(String, Attempt)> {
        match &self.google {
            Some(google) => google.begin().await,
            None => Err(Why::NoGoogle.refusal()),
        }
    }

    /// Signs in who comes back from Google and returns the session. Who is connected
    /// already is found by Google's name for them. Otherwise the address decides, but only
    /// if Google speaks for it; if not, a code goes to the address, and the second text is
    /// the proof, which the browser has to keep for [`Service::confirm_google`].
    pub async fn finish_google(
        &self,
        at: &Attempt,
        state: &str,
        code: &str,
        client: &str,
    ) -> Result<(String, String)> {
        let Some(google) = &self.google else {
            return Err(Why::NoGoogle.refusal());
        };
        let mut who = google.finish(at, state, code).await?;
        let a = match found(self.store.by_google(&who.sub).await)? {
            Some(a) => a,
            None => {
                if !who.verified {
                    return Err(Why::Unconfirmed.refusal());
                }
                who.email = clean_email(&who.email).map_err(|_| Why::BadAddress.refusal())?;
                if !who.speaks_for_address() {
                    let l = Link {
                        name: who.name,
                        google_sub: who.sub,
                        ..Link::to(Purpose::ProvingGoogle, &who.email)
                    };
                    let letter = Letter::to(Says::CodeForGoogle, &who.email);
                    return Ok((String::new(), self.ask_for_code(l, letter, client).await?));
                }
                self.join(who, true).await?
            }
        };
        let (_, session) = self.start(a, "").await?;
        Ok((session, String::new()))
    }

    /// Sends a code to the address of `l`, in a letter to the same, and returns the other
    /// half of the proof, for the browser. Both are needed: with a link that works anywhere,
    /// a click of who reads the mail would finish what a stranger began. Nothing here looks
    /// whether there is an account, so nothing tells.
    pub(super) async fn ask_for_code(
        &self,
        mut l: Link,
        mut letter: Letter,
        client: &str,
    ) -> Result<String> {
        self.may_mail(&l.email, client)?;
        let proof = self.secrets.new_token();
        let code = self.secrets.new_code();
        let now = (self.now)();
        l.token_hash = self.secrets.hash_token(&format!("{proof}{code}"));
        l.expires_at = now + PROOF_LENGTH;
        self.store.put_link(&l, now).await?;
        let (first, second) = code.split_at_checked(5).unwrap_or((&code, ""));
        letter.code = format!("{first}-{second}");
        self.send(letter).await?;
        Ok(proof)
    }

    /// Returns what a code stands for, together with the browser's half of the proof. Codes
    /// are too long to be guessed within their hour, so wrong ones are not counted.
    pub(super) async fn take_code(&self, p: Purpose, proof: &str, code: &str) -> Result<Link> {
        let both = format!("{proof}{}", clean_code(code));
        let hash = self.secrets.hash_token(&both);
        found(self.store.take_link(&hash, p, (self.now)()).await)?.ok_or_else(wrong_code)
    }

    /// Finishes a sign-in with the code of the mail, in the browser that began it.
    pub async fn confirm_google(&self, proof: &str, code: &str) -> Result<(Account, String)> {
        if proof.is_empty() {
            return Err(refusal(
                Kind::NotFound,
                "no sign-in waits for a code in this browser; sign in with Google again",
            ));
        }
        let l = self.take_code(Purpose::ProvingGoogle, proof, code).await?;
        // Perhaps it was connected in the meantime, by an earlier code.
        let a = match found(self.store.by_google(&l.google_sub).await)? {
            Some(a) => a,
            None => {
                let who = Identity {
                    sub: l.google_sub,
                    email: l.email,
                    name: l.name,
                    ..Identity::default()
                };
                self.join(who, false).await?
            }
        };
        self.start(a, "").await
    }

    /// Connects a Google identity with the account of its address, or makes one. The address
    /// is proven; `notify` is for who has read no mail for it yet. An address decides only
    /// about accounts that are kept here: who is who at idp says idp, and two people can
    /// swap their addresses there.
    async fn join(&self, who: Identity, notify: bool) -> Result<Account> {
        let same = self.with(&who.email).await?;
        if let Some(a) = kept_here(&same) {
            if !a.google_sub.is_empty() {
                return Err(Why::OtherGoogle.refusal());
            }
            // First the mail: nothing is connected that the owner cannot hear of.
            if notify && self.mailer.is_some() {
                self.tell_connected(a, &who.sub).await?;
            }
            // Two sign-ins at the same moment: the other one was first.
            let linked = self.store.link_google(a.id, &who.sub).await;
            linked.map_err(|e| match e.is(Kind::Exists) {
                true => Why::GoogleTaken.refusal(),
                false => e,
            })?;
            let a = Account {
                google_sub: who.sub,
                ..a.clone()
            };
            // By a mail they know it: the one above, or the one with the code.
            self.announce(Happened {
                what: What::Connected,
                account: Some(a.clone()),
                provider: "Google".into(),
                told: true,
            })
            .await;
            return Ok(a);
        }
        if !same.is_empty() {
            return Err(Why::KeptByIdp.refusal());
        }
        if !self.options.registration {
            return Err(Why::Closed.refusal());
        }
        let name = clean_name(&who.name).unwrap_or_else(|_| "KataLab user".into());
        let a = Account {
            google_sub: who.sub,
            ..self.new_account(who.email, name)
        };
        self.store.insert(&a).await?;
        self.tell(What::Opened, &a, "").await;
        Ok(a)
    }

    /// Sends the link that undoes a connection. It does not ask `may_mail`: who uses up the
    /// mails of an address must not silence this one, and an account is connected only once.
    async fn tell_connected(&self, a: &Account, sub: &str) -> Result<()> {
        let l = Link {
            account: Some(a.id),
            google_sub: sub.into(),
            ..Link::to(Purpose::UndoingGoogle, &a.email)
        };
        let link = self.link(l, UNDO_FOR, "/google/undo").await?;
        self.send(Letter {
            link,
            ..Letter::to(Says::GoogleConnected, &a.email)
        })
        .await
    }

    /// Undoes a connection with the link of the mail about it. The account has a password to
    /// go on with, here or at idp, or it could not have been without Google before.
    pub async fn disconnect_google(&self, token: &str) -> Result<()> {
        let l = self.take(token, Purpose::UndoingGoogle).await?;
        // Disconnected or deleted in the meantime.
        let a = found(self.store.by_google(&l.google_sub).await)?.ok_or_else(bad_link)?;
        let ended = self.store.unlink_google(a.id).await?;
        self.forget(&ended).await;
        self.tell(What::Disconnected, &a, "Google").await;
        Ok(())
    }

    /// Removes an account with everything in it. `email` is typed again as a confirmation,
    /// `password` is needed if there is one. If idp keeps it, they have to have signed in
    /// lately instead. Wrong passwords count for the limit of `client`.
    pub async fn delete(
        &self,
        c: &Caller,
        email: &str,
        password: &str,
        client: &str,
    ) -> Result<()> {
        let a = &c.account;
        if clean_email(email).ok().as_ref() != Some(&a.email) {
            return Err(refusal(
                Kind::Invalid,
                "type the e-mail address of this account to confirm",
            ));
        }
        if !a.password_hash.is_empty() || !a.kept_by.is_empty() {
            self.ask_again(c, password, client).await?;
        }
        self.remove(a, None).await
    }

    /// Returns the actor of a browser without a session. Its id is nil as long as the
    /// browser is not known.
    pub async fn guest(&self, token: &str) -> Result<Actor> {
        if !self.options.guests {
            return Err(please_sign_in());
        }
        let mut a = Actor {
            guest: true,
            ..Actor::default()
        };
        if token.is_empty() {
            return Ok(a);
        }
        let now = (self.now)();
        let hash = self.secrets.hash_token(token);
        if let Some(id) = found(self.store.guest(&hash, now, now - GUEST_LENGTH).await)? {
            a.id = id;
        }
        Ok(a)
    }

    /// Remembers a new guest and returns the token for the browser.
    pub async fn welcome(&self, client: &str) -> Result<(Actor, String)> {
        let now = (self.now)();
        if !self.guests_from.take(client, now) {
            return Err(refusal(
                Kind::Exhausted,
                "too many new guests from your network; try again later, or sign in",
            ));
        }
        let a = Actor {
            id: (self.new_id)(),
            guest: true,
            ..Actor::default()
        };
        let token = self.secrets.new_token();
        let hash = self.secrets.hash_token(&token);
        self.store
            .put_guest(a.id, &hash, now, now - GUEST_LENGTH)
            .await?;
        Ok((a, token))
    }
}

//! Signing in with the operator's own identity provider, whose client is configured by hand
//! (spec 014). Unlike with Google, nobody is found by an address and nobody gets an account
//! by it: who has one connects it under Account, with a code by mail. Connected by one line
//! it can do more: `way.rs`.

use super::register::wrong_code;
use super::rules::found;
use super::*;
use crate::kernel::{Kind, Result, refusal};

impl Service {
    /// What people call the identity provider of `who`.
    pub(super) fn called(&self, who: &Subject) -> String {
        match self.idp {
            Some(_) => self.options.idp_name.clone(),
            None => self.label_of(&who.issuer),
        }
    }

    /// Returns where to send the browser. To connect an account, the person signs in there
    /// anew, so that nobody connects whoever used the browser last.
    pub async fn begin_idp(&self, connect: bool) -> Result<(String, Attempt)> {
        match &self.idp {
            Some(idp) => idp.begin(connect).await,
            None => Err(Why::NoIdp.refusal()),
        }
    }

    /// Says who comes back from the identity provider. An attempt counts once.
    async fn subject(&self, at: &Attempt, answer: &Answer) -> Result<Subject> {
        let Some(idp) = &self.idp else {
            return Err(Why::NoIdp.refusal());
        };
        let once = || {
            let hash = self.secrets.hash_token(&at.state);
            self.attempts.take(hash, (self.now)())
        };
        if at.state.is_empty() || answer.state != at.state || !once() {
            return Err(Why::Interrupted.refusal());
        }
        idp.finish(at, answer).await
    }

    /// Signs in who comes back from the identity provider and returns the session.
    pub async fn finish_idp(&self, at: &Attempt, answer: &Answer) -> Result<String> {
        let who = self.subject(at, answer).await?;
        let a = found(self.store.by_idp(&who).await)?.ok_or_else(|| Why::IdpUnknown.refusal())?;
        let (_, session) = self.start(a, "").await?;
        Ok(session)
    }

    /// Refuses what would take a connection away from somebody.
    async fn may_connect(&self, a: &Account, who: &Subject) -> Result<()> {
        if !a.idp.is_nobody() {
            return Err(Why::IdpConnected.refusal());
        }
        match found(self.store.by_idp(who).await)? {
            Some(_) => Err(Why::IdpTaken.refusal()),
            None => Ok(()),
        }
    }

    /// Prepares to connect `a`, which is signed in, with who comes back from the identity
    /// provider: a code goes to the address of the account, and what it returns is the
    /// proof, which the browser has to keep for [`Service::confirm_idp`].
    pub async fn connect_idp(
        &self,
        a: &Account,
        at: &Attempt,
        answer: &Answer,
        client: &str,
    ) -> Result<String> {
        let who = self.subject(at, answer).await?;
        self.may_connect(a, &who).await?;
        let l = Link {
            account: Some(a.id),
            idp: who,
            ..Link::to(Purpose::ProvingIdp, &a.email)
        };
        let letter = Letter {
            idp: self.options.idp_name.clone(),
            ..Letter::to(Says::CodeForIdp, &a.email)
        };
        self.ask_for_code(l, letter, client).await
    }

    /// Connects `a` with the code of the mail, in the browser that began.
    pub async fn confirm_idp(&self, a: &Account, proof: &str, code: &str) -> Result<Account> {
        if proof.is_empty() {
            return Err(refusal(
                Kind::NotFound,
                "nothing waits for a code in this browser; begin again under Account",
            ));
        }
        let l = self.take_code(Purpose::ProvingIdp, proof, code).await?;
        if l.email != a.email {
            return Err(wrong_code()); // somebody else has signed in here meanwhile
        }
        self.may_connect(a, &l.idp).await?;
        self.store.link_idp(a.id, &l.idp, None).await?;
        let a = Account {
            idp: l.idp,
            ..a.clone()
        };
        self.announce(Happened {
            what: What::Connected,
            account: Some(a.clone()),
            provider: self.options.idp_name.clone(),
            told: true,
        })
        .await;
        Ok(a)
    }

    /// Undoes the connection and ends every session but this one, which goes on here alone.
    pub async fn disconnect_idp(&self, c: &Caller) -> Result<Account> {
        let a = &c.account;
        if !a.kept_by.is_empty() {
            return Err(refusal(
                Kind::Precondition,
                format!("{} keeps this account; keep it here again first", c.idp),
            ));
        }
        if !a.opens_without_idp(self.google.is_some()) {
            return Err(refusal(
                Kind::Precondition,
                "this is the only way into your account; get a password first with \"Forgot password\" on the sign-in page",
            ));
        }
        let keep = self.secrets.hash_token(&c.token);
        let mut ended = self.store.unlink_idp(a.id, &keep).await?;
        ended.push(c.sid.clone());
        self.forget(&ended).await;
        self.changed();
        self.tell(What::Disconnected, a, &self.called(&a.idp)).await;
        Ok(Account {
            idp: Subject::default(),
            ..a.clone()
        })
    }
}

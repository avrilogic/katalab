//! An account moves to idp, or back (docu/architecture.md, "Who keeps an account"). Its id
//! stays, and with it everything that belongs to it.

use super::rules::{check_new_password, found};
use super::way::no_idp;
use super::*;
use crate::kernel::{Kind, Result, refusal};

impl Caller {
    /// Refuses, unless idp keeps the account and was heard lately.
    fn may_take_back(&self) -> Result<()> {
        if self.account.kept_by.is_empty() {
            return Err(refusal(
                Kind::Precondition,
                "this account is kept here already",
            ));
        }
        if !self.silent.is_empty() || !self.connected {
            return Err(refusal(
                Kind::Unavailable,
                format!("{} does not answer; try again later", self.idp),
            ));
        }
        Ok(())
    }
}

impl Service {
    /// Starts to hand the account over. It asks for the password again: a stolen session
    /// must not give the account away.
    pub async fn begin_move(
        &self,
        c: &Caller,
        password: &str,
        client: &str,
    ) -> Result<(String, String)> {
        let Some((_, there)) = self.connected() else {
            return Err(no_idp());
        };
        let a = &c.account;
        a.may_move()?;
        if !a.idp.is_nobody() && a.idp.issuer != there.issuer {
            return Err(Why::IdpConnected.refusal());
        }
        self.ask_again(c, password, client).await?;
        let moving = Moving {
            email: a.email.clone(),
            name: a.name.clone(),
            password_hash: a.password_hash.clone(),
            administrative: a.admin,
        };
        let w = self.way_of(c, Wish::Move, "/account?done=moved");
        self.begin(w, "", Some(moving), client).await
    }

    /// Sends them to idp, where they sign in once more and say yes.
    pub async fn begin_take_back(&self, c: &Caller, client: &str) -> Result<(String, String)> {
        c.may_take_back()?;
        let w = self.way_of(c, Wish::TakeBack, "/account");
        self.begin(w, &c.account.idp.sub, None, client).await
    }

    /// Says whose account it is, once they are back and choose a password.
    pub async fn taking_back(&self, c: &Caller, token: &str) -> Result<String> {
        self.way_back(c, token).await?;
        Ok(c.account.email.clone())
    }

    async fn way_back(&self, c: &Caller, token: &str) -> Result<Way> {
        let hash = self.secrets.hash_token(token);
        let w = found(self.store.way_by_token(&hash, (self.now)()).await)?
            .filter(|w| {
                w.wish == Wish::TakeBack
                    && w.account_id == Some(c.account.id)
                    && w.session_hash == Some(self.secrets.hash_token(&c.token))
                    && w.person
                        .as_ref()
                        .is_some_and(|who| who.subject.issuer == c.account.kept_by)
            })
            .ok_or_else(|| {
                refusal(
                    Kind::NotFound,
                    "this has expired; begin again on your account page",
                )
            })?;
        c.may_take_back()?;
        Ok(w)
    }

    /// Keeps the account here again, with a password of its own. Until then idp keeps it, so
    /// there is always one way in, and never two.
    pub async fn take_back(&self, c: &Caller, token: &str, password: &str) -> Result<()> {
        let w = self.way_back(c, token).await?;
        check_new_password(password)?;
        let hash = self.secrets.hash_password(password).await;
        let keep = w.session_hash.as_deref();
        let mut ended = self.store.take_back(&c.account, &hash, keep).await?;
        ended.push(c.sid.clone());
        self.forget(&ended).await;
        self.changed();
        self.tell(What::PasswordSet, &c.account, "").await;
        self.done_with(&w).await
    }

    /// Is for the day on which idp is given up, or gone: every account that it keeps is kept
    /// here again, with a new password, and signed out. Then KataLab forgets the connection,
    /// or accounts that are only connected would wait for idp for ever. It asks nobody.
    ///
    /// What it has done so far counts also after an error: nobody sees these passwords
    /// again.
    pub async fn take_all_back(&self) -> (Vec<TakenBack>, Result<()>) {
        let mut done = Vec::new();
        let ended = self.take_back_into(&mut done).await;
        (done, ended)
    }

    async fn take_back_into(&self, done: &mut Vec<TakenBack>) -> Result<()> {
        let mut all = self.store.list().await?;
        // The older one gets the address if two have the same.
        all.sort_by_key(|a| a.id);
        for a in all.into_iter().filter(|a| !a.kept_by.is_empty()) {
            let mut password = self.secrets.new_password();
            let hash = self.secrets.hash_password(&password).await;
            match self.store.take_back(&a, &hash, None).await {
                Err(e) if e.is(Kind::Exists) => password.clear(),
                taken => drop(taken?),
            }
            done.push(TakenBack {
                email: a.email,
                password,
            });
        }
        self.store.forget_idp().await
    }
}

//! Who keeps an account (docu/architecture.md, "Who keeps an account"): KataLab, or idp.
//! Whoever is known at idp is signed in here only as long as idp says so.

use std::sync::Arc;

use super::rules::found;
use super::*;
use crate::kernel::{Actor, Error, Kind, Result, refusal};

pub(super) fn please_sign_in() -> Error {
    refusal(Kind::Unauthenticated, "please sign in")
}

impl Standing {
    /// Refuses a request of this session, unless it goes on. `idp` is what people call it.
    pub(super) fn goes_on(self, idp: &str) -> Result<()> {
        match self.is {
            Is::Goes => Ok(()),
            Is::Rests => Err(refusal(
                Kind::Unavailable,
                format!(
                    "{idp} has not answered for a long time, so nobody knows whether you may still be here; this goes on by itself once it is back"
                ),
            )),
            Is::Closed => Err(refusal(
                Kind::Forbidden,
                format!("{idp} has closed your account, or does not let you use KataLab any more"),
            )),
            Is::Over => Err(please_sign_in()),
        }
    }
}

impl Service {
    /// The line and which idp it leads to, while there is a connection.
    pub(super) fn connected(&self) -> Option<(&Arc<dyn Line>, There)> {
        let line = self.line.as_ref()?;
        Some((line, line.there()?))
    }

    /// What people call an issuer; empty for the one of nobody.
    pub fn label_of(&self, issuer: &str) -> String {
        match self.connected() {
            Some((_, there)) if there.issuer == issuer => there.label,
            _ => issuer
                .split_once("://")
                .map_or_else(String::new, |(_, host)| host.to_owned()),
        }
    }

    /// What people can sign in with beside a password and Google: its name, and its address
    /// if it can keep accounts.
    pub fn offers(&self) -> (String, String) {
        if self.idp.is_some() {
            return (self.options.idp_name.clone(), String::new());
        }
        self.connected()
            .map(|(_, there)| (there.label, there.issuer))
            .unwrap_or_default()
    }

    /// Who an account is at the idp that has a say in it. That is none that is configured
    /// by hand, for it says nothing. While the connection is broken nobody knows which one
    /// it is; then every connected account counts.
    pub(super) fn at_idp(&self, a: &Account) -> Subject {
        let elsewhere = match (&self.line, self.connected()) {
            (None, _) => true,
            (_, Some((_, there))) => there.issuer != a.idp.issuer,
            _ => false,
        };
        match elsewhere {
            true => Subject::default(),
            false => a.idp.clone(),
        }
    }

    /// Asks how a session stands: by the one at idp that it hangs on, or by the account, if
    /// it began here in another way and the account is connected with idp.
    pub(super) async fn stands(&self, sid: &str, who: &Subject) -> Standing {
        match &self.line {
            // Nobody can say any more; they sign in again.
            None if !sid.is_empty() => Standing {
                is: Is::Over,
                sensitive: false,
            },
            Some(line) if !sid.is_empty() => line.session(sid).await,
            Some(line) if !who.is_nobody() => line.account(&who.sub).await,
            _ => Standing {
                is: Is::Goes,
                sensitive: true,
            },
        }
    }

    /// Finds the session with this hash and asks idp how it stands, if it hangs on it. The
    /// errors have words for whoever sent it.
    pub(super) async fn visit(&self, session: &[u8]) -> Result<(Visit, Standing)> {
        let v = found(self.store.by_session(session, (self.now)()).await)?
            .filter(|v| !v.account.ended((self.now)()))
            .ok_or_else(please_sign_in)?;
        let how = self.stands(&v.sid, &self.at_idp(&v.account)).await;
        if how.is == Is::Over {
            self.store.end_session(session).await?;
        }
        how.goes_on(&self.label_of(&v.account.idp.issuer))?;
        Ok((v, how))
    }

    /// Says who the owner of a session token is.
    pub async fn authenticate(&self, token: &str) -> Result<Caller> {
        if token.is_empty() {
            return Err(please_sign_in());
        }
        let (v, how) = self.visit(&self.secrets.hash_token(token)).await?;
        let account = self.as_there(v.account.clone());
        if account != v.account {
            self.store.call_as(&account).await?;
        }
        let issuer = &account.idp.issuer;
        let idp = self.label_of(issuer);
        let silent = match how.sensitive {
            true => String::new(),
            false => idp.clone(),
        };
        Ok(Caller {
            token: token.into(),
            silent,
            since: v.since,
            sid: v.sid,
            at: self.at_idp(&account),
            idp,
            connected: self.connected().is_some_and(|(_, t)| t.issuer == *issuer),
            account,
        })
    }

    /// Finds somebody by their id at idp, for whom idp itself asks: they have the page open
    /// there. `NotFound`: they have no account here (any more).
    pub async fn asked_for(&self, sub: &str) -> Result<Actor> {
        let Some((_, there)) = self.connected() else {
            return Err(refusal(Kind::Unavailable, "KataLab is not connected now"));
        };
        let who = Subject {
            issuer: there.issuer,
            sub: sub.into(),
        };
        let a = self.store.by_idp(&who).await?;
        if a.ended((self.now)()) {
            return Err(refusal(Kind::NotFound, "this account has ended"));
        }
        Ok(Actor {
            id: a.id,
            admin: a.admin,
            ..Actor::default()
        })
    }

    /// Waits until idp says that `c` does not go on, for calls that stay open, and returns
    /// what they are told. For most people that never happens: drop it with the call.
    pub async fn ends(&self, c: &Caller) -> Error {
        let line = match &self.line {
            Some(line) if !c.sid.is_empty() || !c.at.is_nobody() => line,
            _ => return std::future::pending().await,
        };
        loop {
            let how = match c.sid.is_empty() {
                false => line.session_ends(&c.sid).await,
                true => line.account_ends(&c.at.sub).await,
            };
            if let Err(e) = how.goes_on(&c.idp) {
                return e;
            }
        }
    }

    /// Nothing here hangs on these sessions at idp any more.
    pub(super) async fn forget(&self, sids: &[String]) {
        let Some(line) = &self.line else { return };
        for sid in sids.iter().filter(|sid| !sid.is_empty()) {
            line.forget(sid).await;
        }
    }

    /// idp will ask the [`Roster`] again.
    pub(super) fn changed(&self) {
        if let Some(line) = &self.line {
            line.changed();
        }
    }

    /// An account with the name and the address that it has at idp, if idp keeps it.
    pub(super) fn as_there(&self, a: Account) -> Account {
        if a.kept_by.is_empty() || self.at_idp(&a).is_nobody() {
            return a;
        }
        match self.line.as_ref().and_then(|line| line.shown(&a.idp.sub)) {
            Some((email, name)) => a.called_as(&email, &name),
            None => a,
        }
    }
}

/// What idp asks KataLab for when the two compare.
pub struct Roster {
    pub store: Arc<dyn Store>,
}

impl Roster {
    /// All who are connected with somebody there.
    pub async fn linked(&self, issuer: &str) -> Result<Vec<String>> {
        self.subjects(issuer, |_| true).await
    }

    /// Those of them who are admins here: they need more than a password at idp.
    pub async fn administrators(&self, issuer: &str) -> Result<Vec<String>> {
        self.subjects(issuer, |a| a.admin).await
    }

    async fn subjects(&self, issuer: &str, are: fn(&Account) -> bool) -> Result<Vec<String>> {
        let mut all = self.store.linked_with(issuer).await?;
        all.retain(are);
        Ok(all.into_iter().map(|a| a.idp.sub).collect())
    }

    /// How many accounts KataLab keeps itself.
    pub async fn kept_here(&self) -> Result<u64> {
        self.store.count_kept_here().await
    }
}

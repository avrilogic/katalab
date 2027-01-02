//! Somebody has deleted their account at idp for good (docu/architecture.md, "Gone at
//! idp"). Nothing brings it back, so nothing else than that leads here: [`Is::Closed`] can
//! change.

use super::rules::found;
use super::*;
use crate::kernel::{Actor, Duration, Kind, Result, Time, Uuid, refusal};

/// How many accounts idp can let go within a day before an admin has to say yes: a mistake
/// there shall not empty KataLab.
pub const GONE_A_DAY: usize = 5;

/// What becomes of an account whose owner is gone at idp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leaving {
    /// The link goes, and the account keeps the way in that it has here.
    Idp,
    /// It is deleted.
    KataLab,
    /// An admin has to say yes first.
    Later,
    /// The same, and it does already.
    Waits,
}

impl Account {
    /// It is kept here, and somebody gets in without idp. Google counts also while KataLab
    /// does not offer it: that can change.
    fn has_own_way(&self) -> bool {
        self.kept_by.is_empty() && self.opens_without_idp(true)
    }
}

fn judge_leaving(a: &Account, d: Departures) -> Leaving {
    if a.has_own_way() {
        Leaving::Idp
    } else if a.held_at.is_some() {
        Leaving::Waits
    } else if d.gone + d.held >= GONE_A_DAY {
        Leaving::Later
    } else {
        Leaving::KataLab
    }
}

impl Service {
    /// Takes in that idp has deleted `who` for good. After an error it is told again.
    pub async fn gone(&self, who: &Subject) -> Result<()> {
        // They may have come back from there once and never opened an account.
        self.store.forget_ways_of(who).await?;
        let Some(a) = found(self.store.by_idp(who).await)? else {
            return Ok(());
        };
        let now = (self.now)();
        let d = self.store.departures(now - Duration::DAY).await?;
        match judge_leaving(&a, d) {
            Leaving::Idp => return self.separate(&a).await,
            Leaving::KataLab => return self.remove(&a, Some(now)).await,
            Leaving::Later => {
                self.store.hold(a.id, now).await?;
                // Else they know.
                if d.held == 0 {
                    self.announce(Happened {
                        what: What::Held,
                        account: None,
                        provider: self.label_of(&who.issuer),
                        told: false,
                    })
                    .await;
                }
            }
            Leaving::Waits => {}
        }
        Err(refusal(
            Kind::Precondition,
            format!(
                "more than {GONE_A_DAY} accounts went within a day; an admin has to say yes under Administration, Accounts"
            ),
        ))
    }

    /// Is that yes, for those whom somebody has seen: others may wait since.
    pub async fn let_go(&self, actor: &Actor, ids: &[Uuid]) -> Result<()> {
        actor.manages()?;
        for id in ids {
            match found(self.store.by_id(*id).await)? {
                Some(a) if a.held_at.is_none() => {}
                // They have chosen a password since it waits.
                Some(a) if a.has_own_way() => self.separate(&a).await?,
                Some(a) => self.remove(&a, None).await?,
                None => {}
            }
        }
        Ok(())
    }

    /// Takes idp away from an account, which stays with the way in that it has here.
    async fn separate(&self, a: &Account) -> Result<()> {
        if found(self.store.separate(&a.idp).await)?.is_some() {
            self.changed();
            let label = self.label_of(&a.idp.issuer);
            self.tell(What::Disconnected, a, &label).await;
        }
        Ok(())
    }

    /// Deletes an account with everything in it, unless nobody is left then who looks after
    /// KataLab. `gone` is when idp let it go, if that counts for [`GONE_A_DAY`].
    pub(super) async fn remove(&self, a: &Account, gone: Option<Time>) -> Result<()> {
        if a.admin && a.ends_at.is_none() && self.store.other_admins(a.id).await? == 0 {
            return Err(refusal(
                Kind::Precondition,
                "this is the account of the last admin; make somebody else an admin first",
            ));
        }
        let ended = self.store.delete(a, gone).await?;
        self.forget(&ended).await;
        self.changed();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::account;
    use super::*;

    /// What becomes of an account whose owner is gone at idp (docu/architecture.md, "Gone
    /// at idp").
    #[test]
    fn who_leaves_what() {
        let there = Subject {
            issuer: "https://id.example.org".into(),
            sub: "ada".into(),
        };
        let linked = Account {
            idp: there.clone(),
            ..account("ada@example.org")
        };
        let kept = Account {
            kept_by: there.issuer,
            ..linked.clone()
        };
        let google = |a: &Account| Account {
            google_sub: "g".into(),
            ..a.clone()
        };
        let password = Account {
            password_hash: "h".into(),
            ..linked.clone()
        };
        let held = Account {
            held_at: Some(Time::UNIX_EPOCH),
            ..kept.clone()
        };
        for (says, a, gone, held, want) in [
            ("kept there", &kept, 0, 0, Leaving::KataLab),
            ("there, and Google", &google(&kept), 0, 0, Leaving::KataLab),
            ("no other way in", &linked, 0, 0, Leaving::KataLab),
            ("a password here", &password, 9, 0, Leaving::Idp),
            ("Google here", &google(&linked), 0, 9, Leaving::Idp),
            ("the fifth of a day", &kept, 4, 0, Leaving::KataLab),
            ("the sixth", &kept, 5, 0, Leaving::Later),
            ("others wait", &linked, 2, 3, Leaving::Later),
            ("it waits", &held, 0, 1, Leaving::Waits),
        ] {
            let d = Departures { gone, held };
            assert_eq!(judge_leaving(a, d), want, "{says}");
        }
    }
}

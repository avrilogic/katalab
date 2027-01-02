//! Mails wait in the database until the mail server has taken them.

use katalab_core::kernel::{Duration, Result, Time, Uuid, async_trait};

use super::{Mail, Service};
use crate::db::Step;

/// A mail until the mail server has taken it.
#[derive(Clone, Debug, PartialEq)]
pub struct Waiting {
    pub id: Uuid,
    pub mail: Mail,
    /// How often it was tried in vain.
    pub tries: i32,
    /// When it is worth nothing any more.
    pub expires_at: Time,
    /// Names what it tells and whom, if several processes may notice it: the same is written
    /// down once. Empty: only one can.
    pub event: String,
}

impl Waiting {
    fn from(now: Time, id: Uuid, mail: Mail, length: Duration, event: &str) -> Waiting {
        Waiting {
            id,
            mail,
            tries: 0,
            expires_at: now + length,
            event: event.to_owned(),
        }
    }
}

/// Keeps the mails that wait, and whose turn it is to send them.
#[async_trait]
pub trait Store: Send + Sync {
    /// Leaves out what has an event that is there already.
    async fn add(&self, m: &Waiting, now: Time) -> Result<()>;
    /// The same as a part of this step.
    async fn add_in(&self, step: &mut Step, m: &Waiting, now: Time) -> Result<()>;
    /// Begins or goes on with the turn of `sender`, unless somebody else has it, and takes the
    /// mail that runs out first. It is due again after the turn, in case its sender is gone
    /// then. None: nothing is due and the turn is over, or somebody else is sending. They look
    /// again after each mail, so they also send what was written down before this question.
    async fn next(&self, sender: Uuid, now: Time) -> Result<Option<Waiting>>;
    /// It was tried once more in vain.
    async fn put_off(&self, id: Uuid, until: Time) -> Result<()>;
    /// It is sent, or nobody needs it any more. Only that it was there stays, and its event.
    async fn done(&self, id: Uuid, now: Time) -> Result<()>;
    /// Drops what is left of mails that were done before.
    async fn forget(&self, before: Time) -> Result<()>;
}

/// Knows who the mails are for.
#[async_trait]
pub trait People: Send + Sync {
    /// Whether this account is open to its owner. Who is shut out gets no mail any more.
    async fn is_open(&self, account: Uuid) -> Result<bool>;
}

/// How long one process alone sends, counted anew with each mail. If it is gone, another one
/// goes on after that.
pub const TURN: Duration = Duration::MINUTE;
/// Between two tries.
const LONGEST_PAUSE: Duration = Duration::HOUR;
/// So long an event is not told once more.
const REMEMBERED: Duration = Duration::days(30);

impl Service {
    /// Lets a mail wait; [`Service::deliver`] sends it. `length` is how long it is worth
    /// sending. An event that several processes may notice, named with whom it is for, is told
    /// once.
    pub async fn post(&self, m: Mail, length: Duration, event: &str) -> Result<()> {
        if self.mailer.is_none() {
            return Ok(());
        }
        let now = (self.now)();
        let waiting = Waiting::from(now, (self.new_id)(), m, length, event);
        self.store.add(&waiting, now).await
    }

    /// The same as a part of this step, under the id of what it tells.
    pub async fn post_in(
        &self,
        step: &mut Step,
        id: Uuid,
        m: Mail,
        length: Duration,
        event: &str,
    ) -> Result<()> {
        let now = (self.now)();
        let waiting = Waiting::from(now, id, m, length, event);
        self.store.add_in(step, &waiting, now).await
    }

    /// Sends what is due, unless somebody else does, as long as it may `go_on`: it asks before
    /// each mail, and also whether its account is still open. It says what did not go out; that
    /// is tried again until it runs out. Whoever drops it on the way may send a mail twice, for
    /// one that the server has taken must be noted.
    pub async fn deliver(
        &self,
        people: &dyn People,
        go_on: &(dyn Fn() -> bool + Send + Sync),
    ) -> (Vec<String>, Result<()>) {
        let mut failed = Vec::new();
        let done = self.send_all(people, go_on, &mut failed).await;
        (failed, done)
    }

    async fn send_all(
        &self,
        people: &dyn People,
        go_on: &(dyn Fn() -> bool + Send + Sync),
        failed: &mut Vec<String>,
    ) -> Result<()> {
        let Some(mailer) = &self.mailer else {
            return Ok(());
        };
        let sender = (self.new_id)();
        while go_on() {
            let Some(m) = self.store.next(sender, (self.now)()).await? else {
                break;
            };
            let subject = &m.mail.letter.subject;
            if m.expires_at <= (self.now)() {
                failed.push(format!("{subject:?}: given up, it is too old"));
                self.store.done(m.id, (self.now)()).await?;
            } else if let Some(account) = m.mail.account
                && !people.is_open(account).await?
            {
                self.store.done(m.id, (self.now)()).await?;
            } else if let Err(no) = mailer.send(m.id, &m.mail).await {
                failed.push(format!("{subject:?}: {no}"));
                let until = (self.now)() + pause(m.tries);
                self.store.put_off(m.id, until).await?;
            } else {
                self.store.done(m.id, (self.now)()).await?;
            }
        }
        Ok(())
    }

    /// Drops what is over.
    pub async fn tidy(&self) -> Result<()> {
        self.store.forget((self.now)() - REMEMBERED).await
    }
}

/// How long to wait after so many tries before: 1, 2, 4 … minutes.
fn pause(tries: i32) -> Duration {
    let minutes = 1_i64 << tries.clamp(0, 10);
    Duration::minutes(minutes).min(LONGEST_PAUSE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pauses() {
        for (tries, minutes) in [(0, 1), (1, 2), (3, 8), (5, 32), (6, 60), (1000, 60)] {
            assert_eq!(pause(tries), Duration::minutes(minutes), "{tries}");
        }
    }
}

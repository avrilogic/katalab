//! What people are told: a list in the app and mails, as each of them chose
//! (docu/notifications.md). It knows no mail and no address: `news` asks it to tell something,
//! and writes the mail if it says so.

mod offer;
mod ways;

pub mod idp;
pub mod pg;
pub mod rpc;

use std::sync::Arc;

use katalab_core::kernel::{Actor, Clock, Duration, Ids, Result, Time, Uuid, async_trait, fault};

pub use offer::*;
pub use ways::*;

use crate::db::Step;

/// What there is to tell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct News {
    pub kind: Kind,
    /// Names it, if several processes may notice it: it is kept once. Empty: only one can.
    pub event: String,
    pub title: String,
    /// One sentence.
    pub text: String,
    /// The page that it is about, as a path.
    pub target: String,
}

/// One line of somebody's list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: Uuid,
    pub account: Uuid,
    /// The name of its kind. This version may not know it.
    pub kind: String,
    pub event: String,
    pub title: String,
    pub text: String,
    pub target: String,
    pub at: Time,
    /// It is in the list, and does not only wait for the mail of the day.
    pub listed: bool,
    pub read: bool,
    /// The mail of the day has yet to tell it.
    pub daily: bool,
}

/// What the mail of the day tells one person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    pub account: Uuid,
    /// The hour that it is for. It tells what happened before.
    pub until: Time,
    /// The oldest first. None: they have read it all.
    pub entries: Vec<Entry>,
}

/// Selects a page of the list, newest first.
#[derive(Clone, Debug, Default)]
pub struct Filter {
    pub only_new: bool,
    /// The entry that the page starts after; none for the first page.
    pub before: Option<Uuid>,
}

/// The mail that tells an entry now. It waits from the same step on in which the entry is
/// written: if the process dies, both are there or none.
#[async_trait]
pub trait Mailing: Send + Sync {
    /// Lets it wait, under the id of the entry.
    async fn post(&self, step: &mut Step, entry: Uuid) -> Result<()>;
}

/// The same with its limit.
pub struct AtOnce<'a> {
    pub mail: &'a dyn Mailing,
    /// Whether these are enough, the kinds of what mails told at once since then. Then the
    /// mail of the day tells it.
    pub since: Time,
    pub enough: &'a (dyn Fn(&[String]) -> bool + Send + Sync),
}

/// Keeps the entries, and what people chose. Everything that somebody asks for themselves sees
/// only what is the actor's.
#[async_trait]
pub trait Store: Send + Sync {
    async fn entries(&self, actor: &Actor, f: &Filter, limit: usize) -> Result<Vec<Entry>>;
    /// Counts the listed ones that nobody has read.
    async fn count_new(&self, actor: &Actor) -> Result<i64>;
    async fn mark_read(&self, actor: &Actor, ids: &[Uuid], now: Time) -> Result<()>;
    /// Marks all up to this one; what came later stays new.
    async fn mark_read_until(&self, actor: &Actor, last: Uuid, now: Time) -> Result<()>;
    async fn save_ways(&self, actor: &Actor, w: &Ways) -> Result<()>;

    /// What goes for whoever chose nothing if this account did.
    async fn ways(&self, account: Uuid) -> Result<Ways>;
    /// Adds an entry, unless its event is there already, and with it the mail that tells it
    /// at once. It returns whether one does.
    async fn tell(&self, e: &Entry, mail: Option<AtOnce<'_>>) -> Result<bool>;
    /// What the mail of the day has yet to tell of the time before, by account, the oldest
    /// first.
    async fn for_the_day(&self, before: Time) -> Result<Vec<Entry>>;
    /// It has told them.
    async fn told_the_day(&self, account: Uuid, before: Time) -> Result<()>;
    /// Drops what is older.
    async fn forget(&self, before: Time) -> Result<()>;
}

/// So many mails tell one account something at once in 24 hours; then the mail of the day tells
/// the rest.
pub const A_DAY: usize = 30;

/// How many entries come at once.
const PAGE: usize = 40;
/// How long the list goes back.
const KEPT: Duration = Duration::days(90);
/// When the mail of the day goes out, in UTC: a morning in Europe.
const HOUR: Duration = Duration::hours(6);

/// The use cases. None asks for a right: everybody has a list of their own and sees no other.
pub struct Service {
    pub store: Arc<dyn Store>,
    pub now: Clock,
    pub new_id: Ids,
}

impl Service {
    /// Writes news into somebody's list, and down for a mail, now or in the morning, as they
    /// chose. `mail` is the one that could tell it now; without one nothing does. It returns
    /// whether that one waits.
    pub async fn tell(&self, account: Uuid, n: &News, mail: Option<&dyn Mailing>) -> Result<bool> {
        let ways = match n.kind.guards() {
            true => Ways::default(), // there is nothing to choose
            false => self.store.ways(account).await?,
        };
        let way = ways.way(n.kind);
        let mail = mail.filter(|_| way.mail == Mail::AtOnce);
        let daily = way.mail == Mail::Daily;
        if !way.listed && !daily && mail.is_none() {
            return Ok(false);
        }
        let now = (self.now)();
        let n = n.clone();
        let entry = Entry {
            id: (self.new_id)(),
            account,
            kind: n.kind.as_str().to_owned(),
            event: n.event,
            title: n.title,
            text: n.text,
            target: n.target,
            at: now,
            listed: way.listed,
            read: false,
            daily,
        };
        let enough = |sent: &[String]| is_enough(n.kind, sent);
        let mail = mail.map(|mail| AtOnce {
            mail,
            since: now - Duration::DAY,
            enough: &enough,
        });
        self.store.tell(&entry, mail).await
    }

    /// Returns a page of the list, and whether there is more.
    pub async fn entries(&self, actor: &Actor, f: &Filter) -> Result<(Vec<Entry>, bool)> {
        let mut list = self.store.entries(actor, f, PAGE + 1).await?;
        let more = list.len() > PAGE;
        list.truncate(PAGE);
        Ok((list, more))
    }

    /// The number at the bell.
    pub async fn count(&self, actor: &Actor) -> Result<i64> {
        self.store.count_new(actor).await
    }

    /// Marks these entries, and all up to `until`.
    pub async fn mark_read(&self, actor: &Actor, ids: &[Uuid], until: Option<Uuid>) -> Result<()> {
        if !ids.is_empty() {
            self.store.mark_read(actor, ids, (self.now)()).await?;
        }
        match until {
            Some(last) => self.store.mark_read_until(actor, last, (self.now)()).await,
            None => Ok(()),
        }
    }

    /// What somebody chose, or what goes for whoever chose nothing.
    pub async fn ways(&self, actor: &Actor) -> Result<Ways> {
        self.store.ways(actor.id).await
    }

    /// Changes all kinds at once.
    pub async fn choose_preset(&self, actor: &Actor, p: Option<Preset>) -> Result<Ways> {
        let ways = self.ways(actor).await?.with_preset(p)?;
        self.store.save_ways(actor, &ways).await?;
        Ok(ways)
    }

    /// Changes one kind, by its name.
    pub async fn choose(
        &self,
        actor: &Actor,
        kind: &str,
        listed: bool,
        mail: Option<Mail>,
    ) -> Result<Ways> {
        let ways = self.ways(actor).await?.with(kind, listed, mail)?;
        self.store.save_ways(actor, &ways).await?;
        Ok(ways)
    }

    /// Says whom the mail of the day has something to tell. Whoever sends it calls
    /// [`Service::told`] afterwards; until then the same comes again.
    pub async fn due(&self) -> Result<Vec<Summary>> {
        let until = last_hour((self.now)());
        let mut all: Vec<Summary> = Vec::new();
        for e in self.store.for_the_day(until).await? {
            if all.last().is_none_or(|last| last.account != e.account) {
                all.push(Summary {
                    account: e.account,
                    until,
                    entries: Vec::new(),
                });
            }
            // Nobody has to hear of what they have read. But what can never be silent comes
            // anyway: somebody else may have read it.
            let silent = Kind::parse(&e.kind).is_some_and(|k| k.mails().contains(&Mail::Never));
            if let Some(last) = all.last_mut().filter(|_| !e.read || !silent) {
                last.entries.push(e);
            }
        }
        Ok(all)
    }

    /// Notes that a summary is on its way.
    pub async fn told(&self, m: &Summary) -> Result<()> {
        self.store.told_the_day(m.account, m.until).await
    }

    /// Drops what is over.
    pub async fn tidy(&self) -> Result<()> {
        self.store.forget((self.now)() - KEPT).await
    }
}

/// What guards an account is counted by itself: other news must not hold it up.
fn is_enough(kind: Kind, sent: &[String]) -> bool {
    let guards = |name: &str| Kind::parse(name).is_some_and(Kind::guards);
    let alike = sent.iter().filter(|name| guards(name) == kind.guards());
    alike.count() >= A_DAY
}

/// The last time that the hour of the daily mail struck.
fn last_hour(now: Time) -> Time {
    (now - HOUR).replace_time(time::Time::MIDNIGHT) + HOUR
}

/// One error says what went wrong with both.
pub(crate) fn both(one: Result<()>, other: Result<()>) -> Result<()> {
    match (one, other) {
        (Err(one), Err(other)) => Err(fault(format!("{one}\n{other}"))),
        (one, other) => one.and(other),
    }
}

#[cfg(test)]
mod tests {
    use time::{Date, Month};

    use super::*;

    #[test]
    fn the_hour_strikes_once_a_day() {
        let at = |day, hour, second| {
            let day = Date::from_calendar_date(2026, Month::January, day).unwrap();
            day.midnight().assume_utc() + Duration::hours(hour) + Duration::seconds(second)
        };
        for (now, struck) in [
            (at(3, 6, 0), at(3, 6, 0)),
            (at(3, 5, 3599), at(2, 6, 0)),
            (at(3, 23, 1), at(3, 6, 0)),
            (at(4, 0, 0), at(3, 6, 0)),
        ] {
            assert_eq!(last_hour(now), struck, "{now}");
        }
    }
}

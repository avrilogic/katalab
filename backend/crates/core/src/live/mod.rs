//! Tells the open pages of an account what changed on another one. It keeps nothing: a page
//! that was away reads again what it shows.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::mpsc::{Receiver, Sender, channel};

use crate::kernel::{Actor, Kind, Result, Time, Uuid, refusal};

/// One change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Work(Work),
}

/// The code and state of one exercise after a change.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Work {
    pub exercise: String,
    pub source: String,
    pub version: i64,
    /// "untouched", "started" or "solved".
    pub state: String,
    pub changed_at: Option<Time>,
}

/// Pages per account that a [`Hub`] usually has room for: tabs on a few devices.
pub const MAX_WATCHERS: usize = 16;
/// How many events wait for a slow page before it is let go.
pub const BACKLOG: usize = 64;

/// Hands each event to the pages of its account. Its clones are the same hub.
#[derive(Clone)]
pub struct Hub(Arc<Mutex<Pages>>);

struct Pages {
    of: HashMap<Uuid, HashMap<u64, Sender<Event>>>,
    /// The number of the next one.
    next: u64,
    closed: bool,
    max: usize,
}

/// One page. It is gone when this is dropped.
pub struct Watcher {
    events: Receiver<Event>,
    account: Uuid,
    number: u64,
    hub: Hub,
}

impl Watcher {
    /// The next event; none when the page has to come again: it fell behind, or the service
    /// stops.
    pub async fn next(&mut self) -> Option<Event> {
        self.events.recv().await
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        let mut pages = self.hub.pages();
        if let Some(mine) = pages.of.get_mut(&self.account) {
            mine.remove(&self.number);
            if mine.is_empty() {
                pages.of.remove(&self.account);
            }
        }
    }
}

impl Hub {
    /// A hub with room for `max` pages per account.
    pub fn new(max: usize) -> Hub {
        Hub(Arc::new(Mutex::new(Pages {
            of: HashMap::new(),
            next: 0,
            closed: false,
            max,
        })))
    }

    fn pages(&self) -> MutexGuard<'_, Pages> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Starts a watcher for the actor.
    pub fn watch(&self, actor: &Actor) -> Result<Watcher> {
        if actor.guest || actor.id.is_nil() {
            return Err(refusal(
                Kind::Precondition,
                "only members are kept in step across devices",
            ));
        }
        let mut pages = self.pages();
        if pages.closed {
            return Err(refusal(
                Kind::Unavailable,
                "the service is restarting; try again in a moment",
            ));
        }
        let (number, max) = (pages.next, pages.max);
        if pages.of.get(&actor.id).map_or(0, HashMap::len) >= max {
            return Err(refusal(
                Kind::Exhausted,
                "too many pages of your account are open; close some",
            ));
        }
        pages.next += 1;
        let (page, events) = channel(BACKLOG);
        pages.of.entry(actor.id).or_default().insert(number, page);
        Ok(Watcher {
            events,
            account: actor.id,
            number,
            hub: self.clone(),
        })
    }

    /// Hands `e` to every page of the account. It never waits: a page that cannot keep up is
    /// let go and reads everything again when it comes back.
    pub fn publish(&self, account: Uuid, e: Event) {
        let mut pages = self.pages();
        if let Some(mine) = pages.of.get_mut(&account) {
            mine.retain(|_, page| page.try_send(e.clone()).is_ok());
            if mine.is_empty() {
                pages.of.remove(&account);
            }
        }
    }

    /// How many pages of the account watch.
    pub fn watching(&self, account: Uuid) -> usize {
        self.pages().of.get(&account).map_or(0, HashMap::len)
    }

    /// Lets every page go and takes no new ones, so that the service can stop without waiting
    /// for them.
    pub fn close(&self) {
        let mut pages = self.pages();
        pages.closed = true;
        pages.of.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member() -> Actor {
        Actor {
            id: Uuid::now_v7(),
            ..Actor::default()
        }
    }

    fn event(version: i64) -> Event {
        Event::Work(Work {
            exercise: "rustlings/if1".into(),
            version,
            ..Work::default()
        })
    }

    fn kind(w: Result<Watcher>) -> Option<Kind> {
        w.err().and_then(|e| e.kind())
    }

    #[tokio::test]
    async fn each_page_of_the_account_hears_it() {
        let h = Hub::new(MAX_WATCHERS);
        let (me, other) = (member(), member());
        let mut laptop = h.watch(&me).unwrap();
        let mut desktop = h.watch(&me).unwrap();
        let mut stranger = h.watch(&other).unwrap();
        h.publish(me.id, event(3));
        assert_eq!(laptop.next().await, Some(event(3)));
        assert_eq!(desktop.next().await, Some(event(3)));
        assert!(stranger.events.try_recv().is_err(), "another account");
    }

    #[test]
    fn guests_do_not_watch() {
        let h = Hub::new(MAX_WATCHERS);
        let guest = Actor {
            guest: true,
            ..member()
        };
        for a in [guest, Actor::default()] {
            assert_eq!(kind(h.watch(&a)), Some(Kind::Precondition), "{a:?}");
        }
    }

    #[test]
    fn pages_per_account_are_limited() {
        let h = Hub::new(2);
        let me = member();
        let first = h.watch(&me).unwrap();
        let _second = h.watch(&me).unwrap();
        assert_eq!(kind(h.watch(&me)), Some(Kind::Exhausted));
        drop(first);
        let _third = h.watch(&me).expect("one has gone");
        assert!(h.watch(&member()).is_ok(), "another account");
    }

    #[tokio::test]
    async fn a_slow_page_is_let_go() {
        let h = Hub::new(MAX_WATCHERS);
        let me = member();
        let mut slow = h.watch(&me).unwrap();
        for v in 0..=BACKLOG {
            h.publish(me.id, event(v.try_into().unwrap()));
        }
        let mut n = 0;
        while slow.next().await.is_some() {
            n += 1;
        }
        assert_eq!(n, BACKLOG);
        assert_eq!(h.watching(me.id), 0, "the slow page is still counted");
        // It does not take the one that came after it along.
        let _again = h.watch(&me).unwrap();
        drop(slow);
        assert_eq!(h.watching(me.id), 1);
    }

    #[tokio::test]
    async fn closing_ends_every_page() {
        let h = Hub::new(MAX_WATCHERS);
        let me = member();
        let mut w = h.watch(&me).unwrap();
        h.close();
        assert_eq!(w.next().await, None);
        assert_eq!(kind(h.watch(&me)), Some(Kind::Unavailable));
    }
}

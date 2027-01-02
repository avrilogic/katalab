//! The line with everybody who stands in it. It lives in memory, as the service is one
//! process; a restart loses who waits.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::Notify;

use super::super::{Line, Outlook, Runner, Status, Ticket, Who};
use crate::kernel::{Clock, Duration, Result, Time};

/// So long a runner's word about itself counts.
const STATUS_AGE: Duration = Duration::seconds(2);

/// What a run takes as long as nothing is known about it.
const START_TIME: Duration = Duration::seconds(2);

pub(super) struct Hall {
    runners: Vec<Arc<dyn Runner>>,
    pub now: Clock,
    state: Mutex<State>,
}

struct State {
    line: Line,
    entries: HashMap<Ticket, Entry>,
    /// Of each runner, by its place.
    languages: Vec<Vec<String>>,
    /// How long a run of each language takes.
    usual: HashMap<String, Duration>,
    asked: Option<Time>,
}

#[derive(Clone, Default)]
struct Entry {
    /// The place in the line may be another one.
    changed: Arc<Notify>,
    /// A newer run has replaced this one.
    replaced: Arc<Notify>,
}

impl Hall {
    pub fn new(runners: Vec<Arc<dyn Runner>>, now: Clock) -> Hall {
        let state = State {
            line: Line::new(runners.len()),
            entries: HashMap::new(),
            languages: vec![Vec::new(); runners.len()],
            usual: HashMap::new(),
            asked: None,
        };
        Hall {
            runners,
            now,
            state: Mutex::new(state),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn waiting(&self) -> usize {
        self.state().line.waiting()
    }

    /// Nobody waits, runs or is remembered as such.
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        let state = self.state();
        state.entries.is_empty() && state.line.is_empty()
    }

    pub fn enter(self: &Arc<Self>, who: Who, language: &str) -> Result<Place> {
        let mut state = self.state();
        let now = (self.now)();
        let takes = state.usual.get(language).copied().unwrap_or(START_TIME);
        let (ticket, old) = state.line.enter(who, takes, now)?;
        if let Some(old) = old.and_then(|t| state.entries.get(&t)) {
            old.replaced.notify_one();
        }
        let entry = Entry::default();
        state.entries.insert(ticket, entry.clone());
        state.advance(now);
        Ok(Place {
            hall: self.clone(),
            ticket,
            entry,
        })
    }

    /// Moves the usual time of a language a little towards the latest one.
    pub fn learn(&self, language: &str, took: Duration) {
        let mut state = self.state();
        let usual = state.usual.entry(language.to_owned()).or_insert(took);
        *usual += (took - *usual) / 10;
    }

    /// The languages some runner that is ready checks.
    pub fn languages(&self) -> Vec<String> {
        let mut all = self.state().languages.concat();
        all.sort_unstable();
        all.dedup();
        all
    }

    /// Asks every runner how it is, unless that was just done.
    pub async fn ask_runners(self: &Arc<Self>) {
        let now = (self.now)();
        let fresh = {
            let state = self.state();
            let just = state.asked.is_some_and(|then| now - then < STATUS_AGE);
            just && state.line.ready()
        };
        if fresh {
            return;
        }
        // The answer is for everybody, also if this caller leaves.
        let hall = self.clone();
        let asking = tokio::spawn(async move {
            let ask = |(i, runner): (usize, &Arc<dyn Runner>)| {
                let (hall, runner) = (hall.clone(), runner.clone());
                tokio::spawn(async move { hall.heard(i, runner.status().await) })
            };
            let all: Vec<_> = hall.runners.iter().enumerate().map(ask).collect();
            for one in all {
                let _ = one.await;
            }
            hall.state().asked = Some((hall.now)());
        });
        let _ = asking.await;
    }

    fn heard(&self, i: usize, said: Result<Status>) {
        let s = said.ok().filter(|s| s.ready).unwrap_or_default();
        let mut state = self.state();
        state.line.set_runner(i, s.ready, s.capacity);
        state.languages[i] = match s.ready && s.languages.is_empty() {
            true => vec!["rust".to_owned(), "c".to_owned()],
            false => s.languages,
        };
        state.advance((self.now)());
    }
}

impl State {
    /// Fills free places and wakes everybody to look again.
    fn advance(&mut self, now: Time) {
        self.line.next(now);
        for e in self.entries.values() {
            e.changed.notify_one();
        }
    }
}

/// A run's place in the line, and then with a runner. Whoever drops it leaves.
pub(super) struct Place {
    hall: Arc<Hall>,
    ticket: Ticket,
    entry: Entry,
}

/// What a place is worth at the moment.
pub(super) struct View {
    pub outlook: Outlook,
    /// Once it is its turn.
    pub runner: Option<Arc<dyn Runner>>,
    /// Some runner takes runs.
    pub ready: bool,
}

impl Place {
    pub fn look(&self) -> View {
        let state = self.hall.state();
        if let Some(i) = state.line.runner(self.ticket) {
            return View {
                outlook: Outlook::default(),
                runner: self.hall.runners.get(i).cloned(),
                ready: true,
            };
        }
        let forecast = state.line.forecast((self.hall.now)());
        let mut outlook = forecast.get(&self.ticket).copied().unwrap_or_default();
        outlook.starts_in = whole_seconds(outlook.starts_in);
        View {
            outlook,
            runner: None,
            ready: state.line.ready(),
        }
    }

    /// Takes the runner of this place out of service until it answers again.
    pub fn lose_runner(&self) {
        let mut state = self.hall.state();
        if let Some(i) = state.line.runner(self.ticket) {
            state.line.set_runner(i, false, 0);
        }
        state.advance((self.hall.now)());
    }

    pub async fn changed(&self) {
        self.entry.changed.notified().await;
    }

    pub async fn replaced(&self) {
        self.entry.replaced.notified().await;
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut state = self.hall.state();
        state.line.leave(self.ticket);
        state.entries.remove(&self.ticket);
        state.advance((self.hall.now)());
    }
}

/// The nearest one; a half goes up.
fn whole_seconds(d: Duration) -> Duration {
    Duration::seconds((d + Duration::milliseconds(500)).whole_seconds())
}

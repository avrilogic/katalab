//! Who runs where, and who waits.

use std::collections::{HashMap, VecDeque};

use crate::kernel::{Duration, Error, Kind, Result, Time, Uuid, refusal};

/// The limits of the line. They keep the service fair, not safe; safety is the runner's
/// work. These are for members.
pub const MAX_WAITING: usize = 100;
pub const MAX_PER_MINUTE: usize = 30;

pub const MAX_GUESTS_WAITING: usize = 50;
pub const MAX_PER_MINUTE_GUEST: usize = 10;
/// For all guests of one network address.
pub const MAX_PER_MINUTE_ADDRESS: usize = 60;
const MEMBERS_BEFORE_A_GUEST: usize = 3;
/// One place in so many.
const RESERVED_FOR_MEMBERS_BY: usize = 4;

/// Asks for a run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Who {
    pub id: Uuid,
    pub guest: bool,
    /// The network address, for the limit of guests.
    pub address: String,
}

/// Names one run in the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Ticket(u64);

/// The run behind a ticket.
#[derive(Debug)]
struct Run {
    who: Who,
    /// How long it will probably run.
    takes: Duration,
    /// Its runner, and since when; none while it waits.
    at: Option<(usize, Time)>,
}

#[derive(Clone, Copy, Debug, Default)]
struct Place {
    ready: bool,
    capacity: usize,
    used: usize,
}

/// What somebody who waits can expect.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outlook {
    /// In the line, 1 is next; 0 for who does not wait.
    pub position: usize,
    /// How long it will probably take until the run starts.
    pub starts_in: Duration,
}

/// Decides who runs where and who waits. It is the aggregate of this module: every rule
/// about order and fairness is in here, and it knows no clock and no lock.
///
/// Members go before guests. But a guest waits for three members at most, and guests never
/// take all places.
#[derive(Debug, Default)]
pub struct Line {
    runners: Vec<Place>,
    runs: HashMap<Ticket, Run>,
    members: VecDeque<Ticket>,
    guests: VecDeque<Ticket>,
    running: Vec<Ticket>,
    /// How many members got a place while a guest could have.
    passed: usize,
    /// The one run of each person.
    active: HashMap<Uuid, Ticket>,
    recent: HashMap<String, Vec<Time>>,
    swept: Option<Time>,
    tickets: u64,
}

impl Line {
    /// An empty line in front of `n` runners, none of them ready.
    pub fn new(n: usize) -> Line {
        Line {
            runners: vec![Place::default(); n],
            ..Line::default()
        }
    }

    /// Notes what a runner said about itself.
    pub fn set_runner(&mut self, i: usize, ready: bool, capacity: usize) {
        let place = &mut self.runners[i];
        (place.ready, place.capacity) = (ready, capacity);
    }

    /// The number of places at the moment.
    fn capacity(&self) -> usize {
        let ready = self.runners.iter().filter(|p| p.ready);
        ready.map(|p| p.capacity).sum()
    }

    /// Whether any runner takes runs.
    pub fn ready(&self) -> bool {
        self.capacity() > 0
    }

    /// The length of the line.
    pub fn waiting(&self) -> usize {
        self.members.len() + self.guests.len()
    }

    /// Nothing is left of anybody, but for the limits.
    #[cfg(test)]
    pub(super) fn is_empty(&self) -> bool {
        self.runs.is_empty() && self.active.is_empty() && self.waiting() == 0
    }

    /// The runner of a run; none while it waits.
    pub fn runner(&self, t: Ticket) -> Option<usize> {
        Some(self.runs.get(&t)?.at?.0)
    }

    /// Puts a run into the line. A person has one run at most: the older one is returned
    /// and must be ended by the caller. `takes` is how long it will probably run.
    pub fn enter(
        &mut self,
        who: Who,
        takes: Duration,
        now: Time,
    ) -> Result<(Ticket, Option<Ticket>)> {
        if !self.ready() {
            return Err(unavailable());
        }
        self.sweep(now);
        let old = self.active.get(&who.id).copied();
        let waits = old.filter(|t| self.runner(*t).is_none());
        self.refuse(&who, waits.is_some(), now)?;
        if let Some(t) = waits {
            self.drop_out(t);
        }
        self.tickets += 1;
        let t = Ticket(self.tickets);
        for k in keys(&who) {
            let times = self.recent.entry(k).or_default();
            times.retain(|t| is_recent(*t, now));
            times.push(now);
        }
        self.active.insert(who.id, t);
        let queue = if who.guest {
            &mut self.guests
        } else {
            &mut self.members
        };
        queue.push_back(t);
        let at = None;
        self.runs.insert(t, Run { who, takes, at });
        Ok((t, old))
    }

    /// Checks the limits. `waits`: the person already has a place in the line and only
    /// exchanges it.
    fn refuse(&self, who: &Who, waits: bool, now: Time) -> Result<()> {
        let exhausted = |msg: String| Err(refusal(Kind::Exhausted, msg));
        let recent = |k: &str| self.recent.get(k).map_or(0, |times| within(times, now));
        let (most, longest, waiting) = match who.guest {
            true => (MAX_PER_MINUTE_GUEST, MAX_GUESTS_WAITING, self.guests.len()),
            false => (MAX_PER_MINUTE, MAX_WAITING, self.members.len()),
        };
        if who.guest && recent(&address(who)) >= MAX_PER_MINUTE_ADDRESS {
            return exhausted(format!(
                "more than {MAX_PER_MINUTE_ADDRESS} runs in a minute from your network; wait a moment, or sign in"
            ));
        }
        if recent(&who.id.to_string()) >= most {
            let mut msg = format!("more than {most} runs in a minute; wait a moment");
            if who.guest {
                msg += &format!(". With an account it is {MAX_PER_MINUTE}");
            }
            return exhausted(msg);
        }
        if !waits && waiting >= longest {
            return exhausted("too many runs are waiting; try again in a moment".to_owned());
        }
        Ok(())
    }

    fn is_guest(&self, t: Ticket) -> bool {
        self.runs.get(&t).is_some_and(|r| r.who.guest)
    }

    fn order(&self) -> Order {
        Order {
            members: self.members.clone(),
            guests: self.guests.clone(),
            guests_running: self.running.iter().filter(|t| self.is_guest(**t)).count(),
            guest_places: guest_places(self.capacity()),
            passed: self.passed,
        }
    }

    /// Gives free places to who is next and returns who got one. The least busy runner
    /// comes first.
    pub fn next(&mut self, now: Time) -> Vec<Ticket> {
        let mut started = Vec::new();
        let mut order = self.order();
        loop {
            let places = self.runners.iter().enumerate();
            let free = places.filter(|(_, p)| p.ready && p.used < p.capacity);
            let Some((best, _)) = free.min_by_key(|(_, p)| p.used) else {
                break;
            };
            let Some(t) = order.take() else {
                break;
            };
            if let Some(run) = self.runs.get_mut(&t) {
                run.at = Some((best, now));
            }
            self.runners[best].used += 1;
            self.running.push(t);
            started.push(t);
        }
        self.members = order.members;
        self.guests = order.guests;
        self.passed = order.passed;
        started
    }

    /// Ends a run, wherever it is. Leaving twice is fine.
    pub fn leave(&mut self, t: Ticket) {
        let Some(run) = self.runs.remove(&t) else {
            return;
        };
        match run.at {
            Some((runner, _)) => {
                self.runners[runner].used -= 1;
                self.running.retain(|x| *x != t);
            }
            None => self.drop_out(t),
        }
        if self.active.get(&run.who.id) == Some(&t) {
            self.active.remove(&run.who.id);
        }
    }

    /// Plays the line on, as if nobody else came and every run took as long as expected.
    /// Who cannot get a place this way is missing.
    pub fn forecast(&self, now: Time) -> HashMap<Ticket, Outlook> {
        /// Ends then, and is a guest's.
        type Job = (Time, bool);
        let job = |t: &Ticket| {
            let run = self.runs.get(t)?;
            // One that takes longer than expected may end any moment.
            Some(((run.at?.1 + run.takes).max(now), run.who.guest))
        };
        let mut jobs: Vec<Job> = self.running.iter().filter_map(job).collect();
        let mut order = self.order();
        // Of a runner that is lost, runs may be left.
        let mut free = self.capacity().cast_signed() - self.running.len().cast_signed();
        let mut at = now;
        let mut list = HashMap::new();
        while !(order.members.is_empty() && order.guests.is_empty()) {
            if free > 0
                && let Some(t) = order.take()
            {
                free -= 1;
                let outlook = Outlook {
                    position: list.len() + 1,
                    starts_in: at - now,
                };
                list.insert(t, outlook);
                let takes = self.runs.get(&t).map_or(Duration::ZERO, |r| r.takes);
                jobs.push((at + takes, self.is_guest(t)));
                continue;
            }
            let Some(first) = (0..jobs.len()).min_by_key(|i| jobs[*i].0) else {
                break;
            };
            let (ends, guest) = jobs.remove(first);
            at = at.max(ends);
            if guest {
                order.guests_running -= 1;
            }
            free += 1;
        }
        list
    }

    /// Takes a run out of the line.
    fn drop_out(&mut self, t: Ticket) {
        self.members.retain(|x| *x != t);
        self.guests.retain(|x| *x != t);
    }

    /// Forgets who did nothing for a minute.
    fn sweep(&mut self, now: Time) {
        if self.swept.is_some_and(|then| now - then < Duration::MINUTE) {
            return;
        }
        self.swept = Some(now);
        self.recent.retain(|_, times| within(times, now) > 0);
    }
}

/// How many places guests may have at the same time.
fn guest_places(capacity: usize) -> usize {
    if capacity < 2 {
        return capacity;
    }
    capacity - capacity.div_ceil(RESERVED_FOR_MEMBERS_BY)
}

fn address(who: &Who) -> String {
    format!("address {}", who.address)
}

/// Under these the runs of the last minute are counted.
fn keys(who: &Who) -> Vec<String> {
    let mut all = vec![who.id.to_string()];
    if who.guest {
        all.push(address(who));
    }
    all
}

/// How many of these are less than a minute old.
fn within(times: &[Time], now: Time) -> usize {
    times.iter().filter(|t| is_recent(**t, now)).count()
}

fn is_recent(t: Time, now: Time) -> bool {
    now - t < Duration::MINUTE
}

/// The state the rule of the order works on. [`Line::next`] uses it on the real line,
/// [`Line::forecast`] on an imagined one.
struct Order {
    members: VecDeque<Ticket>,
    guests: VecDeque<Ticket>,
    guests_running: usize,
    guest_places: usize,
    passed: usize,
}

impl Order {
    /// Who gets the next free place.
    fn take(&mut self) -> Option<Ticket> {
        let guest = !self.guests.is_empty() && self.guests_running < self.guest_places;
        if !self.members.is_empty() && !(guest && self.passed >= MEMBERS_BEFORE_A_GUEST) {
            if guest {
                self.passed += 1;
            }
            return self.members.pop_front();
        }
        if !guest {
            return None;
        }
        self.guests_running += 1;
        self.passed = 0;
        self.guests.pop_front()
    }
}

pub(super) fn unavailable() -> Error {
    let msg = "running code is not available at the moment; try again later";
    refusal(Kind::Unavailable, msg)
}

#[cfg(test)]
mod tests;

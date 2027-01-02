use std::collections::HashMap;
use std::sync::Mutex;

use crate::kernel::{Duration, Time};

const MAX_FAILURES: usize = 10;
const FAILURE_WINDOW: Duration = Duration::minutes(15);

/// When something happened, by key, as long as it is less than `window` ago. It lives
/// in memory because the service is one process; a restart forgets it.
struct Lately {
    window: Duration,
    times: Mutex<Times>,
}

#[derive(Default)]
struct Times {
    by_key: HashMap<Vec<u8>, Vec<Time>>,
    cleaned: Option<Time>,
}

impl Lately {
    fn new(window: Duration) -> Lately {
        Lately {
            window,
            times: Mutex::default(),
        }
    }

    fn with<T>(&self, work: impl FnOnce(&mut Times) -> T) -> T {
        work(&mut self.times.lock().unwrap_or_else(|e| e.into_inner()))
    }

    fn is_recent(&self, at: Time, now: Time) -> bool {
        now - at < self.window
    }

    /// Notes one more, unless there are `max` already. Once a minute it drops keys whose
    /// window has passed; on every call, made-up keys would make it slower and slower.
    fn note(&self, key: &[u8], now: Time, max: usize) -> bool {
        self.with(|t| {
            if t.cleaned.is_none_or(|at| now - at >= Duration::MINUTE) {
                t.cleaned = Some(now);
                t.by_key
                    .retain(|_, list| list.iter().any(|at| self.is_recent(*at, now)));
            }
            let list = t.by_key.entry(key.to_owned()).or_default();
            list.retain(|at| self.is_recent(*at, now));
            let free = list.len() < max;
            if free {
                list.push(now);
            }
            free
        })
    }
}

/// Allows something so many times in a while.
pub(super) struct Quota {
    max: usize,
    taken: Lately,
}

impl Quota {
    pub fn new(max: usize, window: Duration) -> Quota {
        Quota {
            max,
            taken: Lately::new(window),
        }
    }

    /// Whether `key` may once more, and counts it if so.
    pub fn take(&self, key: impl AsRef<[u8]>, now: Time) -> bool {
        self.taken.note(key.as_ref(), now, self.max)
    }
}

/// Stops guessing: after ten passwords that were wrong for the same e-mail from the same
/// address, further ones wait until the window has passed. Nobody can shut out somebody at
/// another address with it.
pub(super) struct Throttle(Lately);

/// A password that somebody typed and that is about to be checked. It counts as a wrong one
/// from the beginning, so that many at the same moment are no way round the limit, and it
/// stays one unless somebody says otherwise: also if its caller hangs up.
#[must_use]
pub(super) struct Try<'a> {
    throttle: &'a Throttle,
    key: String,
    at: Time,
}

impl Try<'_> {
    /// It was right, which forgets the wrong ones before it.
    pub fn right(self) {
        let wrong = &self.throttle.0;
        wrong.with(|t| t.by_key.remove(self.key.as_bytes()));
    }

    /// Nobody knows whether it was right, so it does not count.
    pub fn undecided(self) {
        self.throttle.0.with(|t| {
            let list = t.by_key.get_mut(self.key.as_bytes());
            if let Some((list, i)) = list.and_then(|list| {
                let i = list.iter().position(|at| *at == self.at)?;
                Some((list, i))
            }) {
                list.remove(i);
            }
        });
    }
}

impl Throttle {
    pub fn new() -> Throttle {
        Throttle(Lately::new(FAILURE_WINDOW))
    }

    /// Lets somebody try a password; none: they have to wait.
    pub fn begin(&self, email: &str, client: &str, now: Time) -> Option<Try<'_>> {
        let key = format!("{email} {client}");
        let free = self.0.note(key.as_bytes(), now, MAX_FAILURES);
        free.then_some(Try {
            throttle: self,
            key,
            at: now,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: Time = Time::UNIX_EPOCH;

    /// Whether somebody may try a password, which is wrong then.
    fn wrong(t: &Throttle, email: &str, now: Time) -> bool {
        t.begin(email, "net", now).is_some()
    }

    #[test]
    fn ten_wrong_ones_block() {
        let t = Throttle::new();
        for i in 0..10 {
            assert!(wrong(&t, "a", NOW + Duration::seconds(i)), "after {i}");
        }
        assert!(!wrong(&t, "a", NOW + Duration::MINUTE), "this key");
        assert!(wrong(&t, "b", NOW), "and no other");
        assert!(t.begin("a", "elsewhere", NOW).is_some(), "nor from there");
        assert!(
            wrong(&t, "a", NOW + FAILURE_WINDOW),
            "the block must end with the window"
        );
        let later = NOW + FAILURE_WINDOW * 2;
        for _ in 0..9 {
            assert!(wrong(&t, "a", later));
        }
        t.begin("a", "net", later).unwrap().right();
        assert!(wrong(&t, "a", later), "a right one forgets the others");
    }

    /// It counts while it is checked, and no more once nobody can say whether it was right.
    #[test]
    fn it_counts_from_the_beginning() {
        let t = Throttle::new();
        let mut open: Vec<Try> = (0..10).map(|_| t.begin("a", "net", NOW).unwrap()).collect();
        assert!(!wrong(&t, "a", NOW), "ten are being checked");
        open.pop().unwrap().undecided();
        assert!(wrong(&t, "a", NOW) && !wrong(&t, "a", NOW), "one is free");
        drop(open);
        assert!(!wrong(&t, "a", NOW), "who hangs up does not get them back");
    }

    #[test]
    fn keys_are_dropped_when_their_window_has_passed_not_while_it_runs() {
        let t = Throttle::new();
        for _ in 0..10 {
            assert!(wrong(&t, "a", NOW));
        }
        let keys = || t.0.with(|t| t.by_key.len());
        let soon = NOW + Duration::minutes(2);
        assert!(wrong(&t, "b", soon));
        assert!(keys() == 2 && !wrong(&t, "a", soon), "it must not be freed");
        assert!(wrong(&t, "b", NOW + Duration::HOUR));
        assert_eq!(keys(), 1, "a key whose window has passed must be gone");
    }

    #[test]
    fn a_quota_counts_by_key_and_window() {
        let q = Quota::new(2, Duration::HOUR);
        assert!(q.take("a", NOW) && q.take("a", NOW + Duration::MINUTE));
        assert!(!q.take("a", NOW + Duration::minutes(2)) && q.take("b", NOW));
        assert!(
            q.take("a", NOW + Duration::HOUR),
            "the first is over, and a refused one did not count"
        );
        assert!(!q.take("a", NOW + Duration::HOUR));
    }
}

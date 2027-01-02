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

    fn count(&self, key: &[u8], now: Time) -> usize {
        self.with(|t| {
            let list = t.by_key.get(key).map_or(&[][..], Vec::as_slice);
            list.iter().filter(|at| self.is_recent(**at, now)).count()
        })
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

/// Stops guessing: after ten failed sign-ins for the same e-mail from the same address,
/// further ones wait until the window has passed.
pub(super) struct Throttle(Lately);

impl Throttle {
    pub fn new() -> Throttle {
        Throttle(Lately::new(FAILURE_WINDOW))
    }

    /// Whether `key` has to wait.
    pub fn blocked(&self, key: &str, now: Time) -> bool {
        self.0.count(key.as_bytes(), now) >= MAX_FAILURES
    }

    /// Notes a failed sign-in.
    pub fn failed(&self, key: &str, now: Time) {
        self.0.note(key.as_bytes(), now, usize::MAX);
    }

    /// Forgets the failures of `key`.
    pub fn succeeded(&self, key: &str) {
        self.0.with(|t| t.by_key.remove(key.as_bytes()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: Time = Time::UNIX_EPOCH;

    #[test]
    fn ten_failures_block() {
        let t = Throttle::new();
        for i in 0..10 {
            assert!(!t.blocked("a", NOW), "blocked after {i} failures");
            t.failed("a", NOW + Duration::seconds(i));
        }
        assert!(t.blocked("a", NOW + Duration::MINUTE), "this key");
        assert!(!t.blocked("b", NOW), "and no other");
        assert!(
            !t.blocked("a", NOW + FAILURE_WINDOW),
            "the block must end with the window"
        );
        t.succeeded("a");
        assert!(
            !t.blocked("a", NOW + Duration::MINUTE),
            "a success forgets the failures"
        );
    }

    #[test]
    fn keys_are_dropped_when_their_window_has_passed_not_while_it_runs() {
        let t = Throttle::new();
        for _ in 0..10 {
            t.failed("a", NOW);
        }
        t.failed("b", NOW + Duration::minutes(2));
        assert!(
            t.blocked("a", NOW + Duration::minutes(2)),
            "cleaning up must not free a blocked key"
        );
        t.failed("b", NOW + Duration::HOUR);
        assert!(
            !t.blocked("a", NOW),
            "a key whose window has passed must be gone"
        );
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

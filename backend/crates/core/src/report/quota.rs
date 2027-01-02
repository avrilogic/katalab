//! How many reports there may be.

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, PoisonError};

use crate::kernel::{Duration, Time};

/// Who counts, and how many they may send in an hour.
pub(super) type Limit = (String, usize);

/// Counts reports per key over the last hour, in memory: the service is one process, and a
/// restart may forget it.
#[derive(Default)]
pub(super) struct Quota(Mutex<HashMap<String, VecDeque<Time>>>);

impl Quota {
    /// Counts one report under every key, or under none if one is used up.
    pub fn take(&self, limits: &[Limit], now: Time) -> bool {
        let mut taken = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        // Reports are rare, so going through all keys costs nothing.
        taken.retain(|_, list| {
            while list.front().is_some_and(|t| now - *t >= Duration::HOUR) {
                list.pop_front();
            }
            !list.is_empty()
        });
        let full = |(key, max): &Limit| taken.get(key).map_or(0, VecDeque::len) >= *max;
        if limits.iter().any(full) {
            return false;
        }
        for (key, _) in limits {
            taken.entry(key.clone()).or_default().push_back(now);
        }
        true
    }
}

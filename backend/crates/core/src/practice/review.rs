//! When solved exercises come back (story 5).

use std::collections::{BTreeMap, HashMap};

use super::{Action, Facts, Kind};
use crate::kernel::{self, Duration, Result, Time, refusal};

/// The days until the next review, one per step.
pub const DEFAULT_INTERVALS: [i32; 5] = [1, 3, 7, 16, 35];

const DAY: Duration = Duration::DAY;

/// Refuses intervals that cannot be: 2 to 10 steps, rising, from 1 day to a year.
pub fn check_intervals(list: &[i32]) -> Result<()> {
    let no = |msg: String| Err(refusal(kernel::Kind::Invalid, msg));
    if !(2..=10).contains(&list.len()) {
        return no(format!("give 2 to 10 intervals, not {}", list.len()));
    }
    for (i, n) in list.iter().enumerate() {
        if !(1..=365).contains(n) {
            return no(format!("an interval is from 1 to 365 days, not {n}"));
        }
        if i > 0 && *n <= list[i - 1] {
            return no("each interval must be longer than the one before".to_owned());
        }
    }
    Ok(())
}

/// Where an exercise stands with its reviews.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Review {
    pub exercise: String,
    /// When it was solved first.
    pub solved: Time,
    /// From 1 to the number of intervals.
    pub step: usize,
    /// When the next review is.
    pub due: Time,
    /// This and `failed` count the decisive reviews.
    pub passed: i32,
    pub failed: i32,
    /// The last decisive review.
    pub last: Option<Time>,
}

/// A review run that counts.
pub(super) struct Decisive {
    pub at: Time,
    pub passed: bool,
}

pub(super) struct Scheduled {
    pub review: Review,
    pub decisive: Vec<Decisive>,
}

/// For every solved exercise, when its next review is due. Only the first review run after a
/// review fell due decides; it may come up to a day early, as days begin at different hours
/// in different places.
pub fn reviews(f: &Facts) -> BTreeMap<String, Review> {
    let all = schedule(f).into_iter();
    all.map(|(e, s)| (e.to_owned(), s.review)).collect()
}

#[derive(Default)]
struct Solve {
    runs: i32,
    helped: bool,
    /// The run that did it, and when.
    solved: Option<(i32, Time)>,
}

pub(super) fn schedule<'a>(f: &Facts<'a>) -> BTreeMap<&'a str, Scheduled> {
    let intervals = match f.intervals {
        [] => &DEFAULT_INTERVALS[..],
        given => given,
    };
    let mut solves: HashMap<&str, Solve> = HashMap::new();
    let mut reviews: HashMap<&str, Vec<&Action>> = HashMap::new();
    for a in f.actions {
        if a.kind.is_review() {
            reviews.entry(&a.counts_for).or_default().push(a);
            continue;
        }
        if a.kind == Kind::Reset {
            continue;
        }
        let s = solves.entry(&a.exercise).or_default();
        if s.solved.is_some() {
            continue;
        }
        match a.kind {
            Kind::RunFailed => s.runs += 1,
            Kind::RunPassed => {
                s.runs += 1;
                s.solved = Some((s.runs, a.at));
            }
            Kind::TooEasy => s.solved = Some((1, a.at)),
            _ => s.helped = true,
        }
    }

    let wait = |step: usize| Duration::days(intervals[step - 1].into());
    let follow = |exercise: &str, solved: Time, step: usize| {
        let step = step.min(intervals.len());
        let mut r = Review {
            exercise: exercise.to_owned(),
            solved,
            step,
            due: solved + wait(step),
            passed: 0,
            failed: 0,
            last: None,
        };
        let mut decisive = Vec::new();
        for a in reviews.get(exercise).into_iter().flatten() {
            let again = r.last.is_some_and(|l| a.at < l + Duration::hours(12));
            if a.at < r.due - DAY || again {
                continue;
            }
            let passed = a.kind == Kind::ReviewPassed;
            if passed {
                r.passed += 1;
                r.step = (r.step + 1).min(intervals.len());
            } else {
                r.failed += 1;
                r.step = 1;
            }
            r.last = Some(a.at);
            r.due = a.at + wait(r.step);
            decisive.push(Decisive { at: a.at, passed });
        }
        Scheduled {
            review: r,
            decisive,
        }
    };

    let mut out = BTreeMap::new();
    for (e, s) in solves {
        if let Some((attempts, at)) = s.solved {
            let step = match attempts {
                3.. => 1,
                _ if s.helped => 1,
                2 => 2,
                _ => 3,
            };
            out.insert(e, follow(e, at, step));
        }
    }
    for (e, at) in f.solved {
        let before = out.entry(e.as_str());
        before.or_insert_with(|| follow(e, *at, 3));
    }
    out
}

/// The reviews that are due, the longest due first.
pub fn due(reviews: &BTreeMap<String, Review>, now: Time) -> Vec<&Review> {
    let mut list: Vec<&Review> = reviews.values().filter(|r| r.due <= now).collect();
    list.sort_by_key(|r| r.due);
    list
}

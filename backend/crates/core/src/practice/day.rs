use std::collections::HashSet;

use time::{Date, Month};

use super::{Action, Entry, EntryKind, MOST, State, Why};
use crate::kernel::{Duration, Kind, Result, Time, refusal};

/// What a store keeps of a day's list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayData {
    /// YYYY-MM-DD in the member's time zone.
    pub day: String,
    pub entries: Vec<Entry>,
    /// The key of the profile the list was chosen for.
    pub profile_version: i64,
    /// Says why the list has changed; empty if it has not.
    pub note: String,
    pub version: i64,
    /// When the list was made; a review after it ticks its entry. Always there on a list
    /// that is written.
    pub made_at: Option<Time>,
}

/// A member's list of one day (story 4). It is the aggregate of the list; a change goes
/// through its methods.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Day {
    d: DayData,
    written: bool,
}

impl Day {
    /// The list as it is first chosen.
    pub fn new(day: &str, entries: Vec<Entry>, profile_version: i64, now: Time) -> Day {
        let d = DayData {
            day: day.to_owned(),
            entries,
            profile_version,
            note: String::new(),
            version: 0,
            made_at: Some(now),
        };
        Day { d, written: true }
    }

    /// For stores.
    pub fn restore(d: DayData) -> Day {
        Day { d, written: false }
    }

    pub fn data(&self) -> &DayData {
        &self.d
    }

    /// Whether there is something to save.
    pub fn changed(&self) -> bool {
        self.written
    }

    /// For stores: the same list as it is after writing it.
    pub fn saved(&self) -> Day {
        let mut s = Day::restore(self.d.clone());
        s.d.version += 1;
        s
    }

    /// Marks the exercises that are solved now as done, and the reviews that were made since
    /// the list.
    pub fn tick(&mut self, solved: &HashSet<String>, actions: &[Action]) {
        let made_at = self.d.made_at;
        let made = |a: &&Action| a.kind.is_review() && Some(a.at) > made_at;
        let reviewed = actions.iter().filter(made).map(|a| &a.exercise);
        let reviewed: HashSet<&String> = reviewed.collect();
        for e in &mut self.d.entries {
            if e.kind != EntryKind::Exercise || e.state != State::Open {
                continue;
            }
            let done = match e.why {
                Why::Again => reviewed.contains(&e.target),
                _ => solved.contains(&e.target),
            };
            if done {
                (e.state, self.written) = (State::Done, true);
            }
        }
    }

    /// Whether the list was chosen for another profile.
    pub fn stale(&self, profile_version: i64) -> bool {
        self.d.profile_version != profile_version
    }

    /// The entries that stay when the list is chosen again: all but the open ones.
    pub fn kept(&self) -> Vec<Entry> {
        let kept = self.d.entries.iter().filter(|e| e.state != State::Open);
        kept.cloned().collect()
    }

    /// Replaces the open entries by those chosen for a new profile, and says so (story 3,
    /// scenario 4).
    pub fn refresh(&mut self, entries: Vec<Entry>, profile_version: i64) {
        self.d.entries.retain(|e| e.state != State::Open);
        self.d.entries.extend(entries);
        self.d.profile_version = profile_version;
        self.d.note = "Your list has changed to follow what matters to you.".to_owned();
        self.written = true;
    }

    /// Takes an open entry off the list, or ticks an explainer as done. `to` is none if what
    /// the caller named is no state, `version` the one the caller has read.
    pub fn change(&mut self, i: i32, to: Option<State>, version: i64) -> Result<()> {
        self.read_at(version)?;
        let entry = usize::try_from(i).ok();
        let Some(e) = entry.and_then(|i| self.d.entries.get_mut(i)) else {
            let msg = format!("there is no entry {i} on this list");
            return Err(refusal(Kind::NotFound, msg));
        };
        let no = |msg: &str| Err(refusal(Kind::Precondition, msg));
        if e.state != State::Open {
            return no("this entry is no longer open");
        }
        let to = match (to, e.kind) {
            (Some(to @ State::NotNow), _) => to,
            (Some(to @ State::Easy), EntryKind::Exercise) => to,
            (Some(to @ State::Done), EntryKind::Explainer) => to,
            (Some(State::Done), _) => return no("an exercise is done when it is solved"),
            (Some(State::Easy), _) => return no("only an exercise can be too easy"),
            (None | Some(State::Open), _) => {
                let to = to.map(State::as_str).unwrap_or_default();
                let msg = format!("an entry cannot become {to:?}");
                return Err(refusal(Kind::Invalid, msg));
            }
        };
        e.state = to;
        self.d.note.clear();
        self.written = true;
        Ok(())
    }

    /// Puts one more entry at the end. `version` is the one the caller has read.
    pub fn add(&mut self, mut e: Entry, version: i64) -> Result<()> {
        self.read_at(version)?;
        const ENOUGH: usize = 3 * MOST;
        if self.d.entries.len() >= ENOUGH {
            let msg = format!("that is enough for one day; there are at most {ENOUGH} entries");
            return Err(refusal(Kind::Exhausted, msg));
        }
        e.why = Why::More;
        e.reason = format!("One more: {}", lower(&e.reason));
        self.d.entries.push(e);
        self.d.note.clear();
        self.written = true;
        Ok(())
    }

    fn read_at(&self, version: i64) -> Result<()> {
        if version == self.d.version {
            return Ok(());
        }
        let msg = "the list has changed in the meantime; please look at it again";
        Err(refusal(Kind::Conflict, msg))
    }

    /// Whether nothing is open and something was done.
    pub fn finished(&self) -> bool {
        let any = |s: State| self.d.entries.iter().any(|e| e.state == s);
        !any(State::Open) && any(State::Done)
    }
}

/// The first letter in lower case.
fn lower(s: &str) -> String {
    let mut s = s.to_owned();
    if let Some(first) = s.get_mut(..1) {
        first.make_ascii_lowercase();
    }
    s
}

/// A day as it is written everywhere: YYYY-MM-DD, and nothing else.
pub fn date(day: &str) -> Option<Date> {
    let number = |from: usize, to: usize| {
        let part = day.get(from..to)?;
        let digits = part.bytes().all(|b| b.is_ascii_digit());
        part.parse::<u16>().ok().filter(|_| digits)
    };
    if day.len() != 10 || day.get(4..5) != Some("-") || day.get(7..8) != Some("-") {
        return None;
    }
    let month = Month::try_from(u8::try_from(number(5, 7)?).ok()?).ok()?;
    let of_month = u8::try_from(number(8, 10)?).ok()?;
    Date::from_calendar_date(number(0, 4)?.into(), month, of_month).ok()
}

/// Refuses a date that is not today somewhere: more than a day away from the server's.
pub fn check_day(day: &str, now: Time) -> Result<()> {
    let Some(there) = date(day) else {
        let msg = format!("the day is written YYYY-MM-DD, not {day:?}");
        return Err(refusal(Kind::Invalid, msg));
    };
    let here = now.date();
    if (there - here).abs() > Duration::DAY {
        let msg = format!("{day} is not today; please check the clock of your device");
        return Err(refusal(Kind::Invalid, msg));
    }
    Ok(())
}

//! How well somebody masters a concept.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::schedule;
use crate::kernel::{Duration, Time};

/// What an action is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    RunPassed,
    RunFailed,
    /// The hint of an exercise was opened.
    Hint,
    /// A question to the tutor about an exercise was paid for.
    Tutor,
    /// Lets a concept, or with none the whole map, start again.
    Reset,
    /// The member said an exercise of today's list was too easy. It counts like a solution
    /// at the first try.
    TooEasy,
    /// This and the next are review runs (story 5).
    ReviewPassed,
    ReviewFailed,
}

names!(Kind {
    RunPassed = "run_passed",
    RunFailed = "run_failed",
    Hint = "hint",
    Tutor = "tutor",
    Reset = "reset",
    TooEasy = "too_easy",
    ReviewPassed = "review_passed",
    ReviewFailed = "review_failed",
});

impl Kind {
    pub(super) fn is_review(self) -> bool {
        matches!(self, Kind::ReviewPassed | Kind::ReviewFailed)
    }
}

/// One thing a member did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    pub at: Time,
    /// Empty for a reset.
    pub exercise: String,
    pub kind: Kind,
    /// Of a reset; empty for the whole map.
    pub concept: String,
    /// Of a review: the exercise it counts for.
    pub counts_for: String,
}

/// What the rules need of a concept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Concept {
    pub id: String,
    pub name: String,
    pub area: String,
}

/// Says that an exercise trains a concept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    pub concept: String,
    pub main: bool,
}

/// A level in words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    New,
    Learning,
    Solid,
    Mastered,
}

names!(Step {
    New = "new",
    Learning = "learning",
    Solid = "solid",
    Mastered = "mastered",
});

/// How sure the map is about a level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Certainty {
    Low,
    Medium,
    High,
}

names!(Certainty {
    Low = "low",
    Medium = "medium",
    High = "high",
});

/// Where a member stands with a concept.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub concept: String,
    pub step: Step,
    pub certainty: Certainty,
    /// From 0 to 1, forgetting included.
    pub value: f64,
    /// Always there on a map.
    pub last_practice: Option<Time>,
    pub fading: bool,
    /// Say in plain sentences what led to the level.
    pub reasons: Vec<String>,
}

/// Everything the rule looks at.
#[derive(Clone, Copy)]
pub struct Facts<'a> {
    /// In the order of time.
    pub actions: &'a [Action],
    /// When each solved exercise was solved first. An exercise solved without a recorded
    /// run was solved before attempts were counted.
    pub solved: &'a BTreeMap<String, Time>,
    /// Of each exercise.
    pub tags: &'a BTreeMap<String, Vec<Tag>>,
    /// In their order.
    pub concepts: &'a [Concept],
    /// Of the reviews in days; [`super::DEFAULT_INTERVALS`] if empty.
    pub intervals: &'a [i32],
}

// The numbers of the rule; plan.md explains them.
const FADE_AFTER: Duration = Duration::days(21);
const MONTH: Duration = Duration::days(30);
const FADE_MONTH: f64 = 0.2;
const FADE_MOST: f64 = 0.4;
const SOLID_FROM: f64 = 0.6;
const MASTER_FROM: f64 = 0.85;
const MEDIUM_FROM: f64 = 1.5;
const HIGH_FROM: f64 = 3.0;

/// What happened on one exercise since the last reset of a concept.
#[derive(Default)]
struct Outcome {
    runs: i32,
    fails: i32,
    /// The run that solved it; 0 if none did.
    attempts: i32,
    /// Solved before attempts were counted.
    earlier: bool,
    too_easy: bool,
    hint: bool,
    tutor: i32,
    /// None: nothing happened.
    last: Option<Time>,
    score: f64,
    weight: f64,
    /// Decisive reviews and what one of them weighs here.
    reviews_passed: i32,
    reviews_failed: i32,
    review_weight: f64,
}

impl Outcome {
    fn note(&mut self, a: &Action) {
        self.last = Some(a.at);
        if self.earlier || self.attempts > 0 {
            return;
        }
        match a.kind {
            Kind::RunFailed => {
                self.runs += 1;
                self.fails += 1;
            }
            Kind::RunPassed => {
                self.runs += 1;
                self.attempts = self.runs;
            }
            Kind::Hint => self.hint = true,
            Kind::Tutor => self.tutor += 1,
            Kind::TooEasy => (self.attempts, self.too_easy) = (1, true),
            Kind::Reset | Kind::ReviewPassed | Kind::ReviewFailed => {}
        }
    }

    fn rate(&mut self, main: bool) {
        if self.earlier {
            (self.score, self.weight) = (0.7, 0.5);
        } else if self.attempts > 0 {
            let mut score = f64::max(0.3, 1.0 - 0.15 * f64::from(self.attempts - 1));
            if self.hint {
                score -= 0.15;
            }
            score -= f64::min(0.3, 0.1 * f64::from(self.tutor));
            (self.score, self.weight) = (f64::max(0.0, score), 1.0);
        } else if self.fails > 0 {
            (self.score, self.weight) = (0.0, f64::from(self.fails.min(3)) / 3.0);
        }
        self.review_weight = 1.0;
        if !main {
            self.weight /= 2.0;
            self.review_weight = 0.5;
        }
    }
}

/// The level of every concept that was touched since its last reset, in the order of the
/// concepts. The same facts and the same now give the same map.
pub fn map(f: &Facts, now: Time) -> Vec<Level> {
    let mut all = None;
    let mut since: HashMap<&str, Time> = HashMap::new();
    let mut passed: HashSet<&str> = HashSet::new();
    let mut by_exercise: HashMap<&str, Vec<&Action>> = HashMap::new();
    for a in f.actions {
        match a.kind {
            Kind::Reset if a.concept.is_empty() => all = Some(a.at),
            Kind::Reset => _ = since.insert(&a.concept, a.at),
            Kind::RunPassed | Kind::TooEasy => _ = passed.insert(&a.exercise),
            _ => {}
        }
        if a.kind != Kind::Reset && !a.kind.is_review() {
            by_exercise.entry(&a.exercise).or_default().push(a);
        }
    }
    // The order of the exercises is that of their ids: it decides how the sums are rounded.
    let mut tagged: HashMap<&str, Vec<(&str, bool)>> = HashMap::new();
    for (e, tags) in f.tags {
        for t in tags {
            tagged.entry(&t.concept).or_default().push((e, t.main));
        }
    }
    let schedule = schedule(f);

    let mut levels = Vec::new();
    for c in f.concepts {
        let from = all.max(since.get(c.id.as_str()).copied());
        let mut list = Vec::new();
        for &(e, main) in tagged.get(c.id.as_str()).into_iter().flatten() {
            let mut o = Outcome::default();
            let before = f.solved.get(e).filter(|_| !passed.contains(e));
            if let Some(&at) = before.filter(|at| Some(**at) > from) {
                (o.earlier, o.last) = (true, Some(at));
            }
            let actions = by_exercise.get(e).into_iter().flatten();
            for a in actions.filter(|a| Some(a.at) > from) {
                o.note(a);
            }
            let reviews = schedule.get(e).into_iter().flat_map(|s| &s.decisive);
            for d in reviews.filter(|d| Some(d.at) > from) {
                o.last = o.last.max(Some(d.at));
                match d.passed {
                    true => o.reviews_passed += 1,
                    false => o.reviews_failed += 1,
                }
            }
            if o.last.is_some() {
                o.rate(main);
                list.push(o);
            }
        }
        if !list.is_empty() {
            levels.push(level(&c.id, &list, from, now));
        }
    }
    levels
}

fn level(concept: &str, list: &[Outcome], reset: Option<Time>, now: Time) -> Level {
    let (mut sum, mut weight) = (0.0, 0.0);
    for o in list {
        sum += o.score * o.weight + f64::from(o.reviews_passed) * o.review_weight;
        weight += o.weight + f64::from(o.reviews_passed + o.reviews_failed) * o.review_weight;
    }
    let mut value = if weight > 0.0 { sum / weight } else { 0.0 };
    let certainty = if weight >= HIGH_FROM {
        Certainty::High
    } else if weight >= MEDIUM_FROM {
        Certainty::Medium
    } else {
        Certainty::Low
    };
    let last_practice = list.iter().filter_map(|o| o.last).max();
    let idle = last_practice.map_or(Duration::ZERO, |at| now - at);
    let fading = idle >= FADE_AFTER;
    if fading {
        let over = (idle - FADE_AFTER).whole_nanoseconds() as f64;
        let months = over / MONTH.whole_nanoseconds() as f64;
        value *= 1.0 - f64::min(FADE_MOST, FADE_MONTH * months);
    }
    let step = if weight == 0.0 {
        Step::New
    } else if value < SOLID_FROM {
        Step::Learning
    } else if value < MASTER_FROM || certainty != Certainty::High {
        Step::Solid
    } else {
        Step::Mastered
    };
    let mut l = Level {
        concept: concept.to_owned(),
        step,
        certainty,
        value,
        last_practice,
        fading,
        reasons: Vec::new(),
    };
    l.reasons = reasons(list, &l, reset, now);
    l
}

fn reasons(list: &[Outcome], l: &Level, reset: Option<Time>, now: Time) -> Vec<String> {
    let (mut solved, mut first, mut slow, mut unsolved, mut fails) = (0, 0, 0, 0, 0);
    let (mut easy, mut earlier) = (0, 0);
    for o in list {
        if o.too_easy {
            easy += 1;
        } else if o.earlier {
            earlier += 1;
        } else if o.attempts > 0 {
            solved += 1;
            first += i32::from(o.attempts == 1);
            slow += i32::from(o.attempts >= 3);
        } else if o.fails > 0 {
            unsolved += 1;
            fails += o.fails;
        }
    }
    let evidence = list.iter().filter(|o| o.weight > 0.0).count();
    let passed: i32 = list.iter().map(|o| o.reviews_passed).sum();
    let reviewed = passed + list.iter().map(|o| o.reviews_failed).sum::<i32>();
    let hints: i32 = list.iter().map(|o| i32::from(o.hint)).sum();
    let tutor: i32 = list.iter().map(|o| o.tutor).sum();

    let mut r = Vec::new();
    if solved > 0 {
        r.push(format!("Solved {first} of {solved} at the first try."));
    }
    if slow > 0 {
        let slow = count(slow, "exercise");
        r.push(format!("Needed three runs or more on {slow}."));
    }
    if unsolved > 0 {
        let (unsolved, fails) = (count(unsolved, "exercise"), count(fails, "failed run"));
        r.push(format!("Not solved yet: {unsolved}, after {fails}."));
    }
    match easy {
        0 => {}
        1 => r.push("Said 1 exercise was too easy.".to_owned()),
        _ => r.push(format!("Said {easy} exercises were too easy.")),
    }
    if earlier > 0 {
        r.push(format!("Solved {earlier} before KataLab counted attempts."));
    }
    if reviewed > 0 {
        r.push(format!("Passed {passed} of {}.", count(reviewed, "review")));
    }
    if hints > 0 {
        r.push(format!("Opened the hint on {}.", count(hints, "exercise")));
    }
    if tutor > 0 {
        r.push(format!("Asked the tutor {} before solving.", times(tutor)));
    }
    if l.step == Step::New {
        r.push("Opened, but not run yet.".to_owned());
    } else if evidence == 1 {
        r.push("Only one exercise so far, so this is not certain yet.".to_owned());
    } else if l.certainty == Certainty::Low {
        r.push("Little practice so far, so this is not certain yet.".to_owned());
    }
    if let Some(last) = l.last_practice.filter(|_| l.fading) {
        r.push(format!("Last practice {}: it is fading.", ago(last, now)));
    }
    if let Some(reset) = reset {
        r.push(format!("Started again {}.", ago(reset, now)));
    }
    r
}

fn count(n: i32, thing: &str) -> String {
    match n {
        1 => format!("1 {thing}"),
        _ => format!("{n} {thing}s"),
    }
}

fn times(n: i32) -> String {
    match n {
        1 => "once".to_owned(),
        2 => "twice".to_owned(),
        _ => format!("{n} times"),
    }
}

pub(super) fn ago(t: Time, now: Time) -> String {
    match (now - t).whole_days() {
        0 => "today".to_owned(),
        1 => "yesterday".to_owned(),
        days => format!("{days} days ago"),
    }
}

/// The importance of an area, from 0 (not at all) to 4 (very), until the profile sets it.
pub const MIDDLE: i32 = 2;

/// Up to three concepts where the gap between importance and level is largest, the largest
/// first. Only touched concepts count, and none of an area that does not matter at all.
pub fn gains(
    levels: &[Level],
    concepts: &[Concept],
    importance: &BTreeMap<String, i32>,
) -> Vec<String> {
    let places = concepts.iter().enumerate();
    let places: HashMap<&str, (usize, &str)> = places
        .map(|(i, c)| (c.id.as_str(), (i, c.area.as_str())))
        .collect();
    let mut gaps = Vec::new();
    for l in levels {
        let (place, area) = places.get(l.concept.as_str()).copied().unwrap_or_default();
        let importance = importance.get(area).copied().unwrap_or(MIDDLE);
        let gap = f64::from(importance) / 4.0 - l.value;
        if importance != 0 && gap > 0.0 {
            gaps.push((gap, place, &l.concept));
        }
    }
    gaps.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    gaps.into_iter().take(3).map(|g| g.2.clone()).collect()
}

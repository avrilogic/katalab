//! The tests of the rules, with a small shelf of exercises.

mod level;
mod review;
mod today;

use std::collections::{BTreeMap, HashSet};
use std::sync::LazyLock;

use time::{Date, Month};

use super::*;
use crate::kernel::{Duration, Time};

const DAY: Duration = Duration::DAY;

fn december(day: u8, hour: u8, minute: u8) -> Time {
    let day = Date::from_calendar_date(2026, Month::December, day).unwrap();
    day.with_hms(hour, minute, 0).unwrap().assume_utc()
}

fn start() -> Time {
    december(1, 9, 0)
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn concepts(list: &[(&str, &str, &str)]) -> Vec<Concept> {
    let concept = |&(id, name, area): &(&str, &str, &str)| Concept {
        id: id.into(),
        name: name.into(),
        area: area.into(),
    };
    list.iter().map(concept).collect()
}

/// Exercises with their concepts, the main one first.
fn tags(list: &[(&str, &[&str])]) -> BTreeMap<String, Vec<Tag>> {
    let tag = |(i, k): (usize, &&str)| Tag {
        concept: (*k).into(),
        main: i == 0,
    };
    let tags = |concepts: &[&str]| concepts.iter().enumerate().map(tag).collect();
    list.iter().map(|(e, k)| ((*e).into(), tags(k))).collect()
}

/// Nothing solved, no tags.
static NO_TIMES: BTreeMap<String, Time> = BTreeMap::new();
static NO_TAGS: BTreeMap<String, Vec<Tag>> = BTreeMap::new();

fn facts(actions: &[Action]) -> Facts<'_> {
    Facts {
        actions,
        solved: &NO_TIMES,
        tags: &NO_TAGS,
        concepts: &[],
        intervals: &[],
    }
}

/// Builds actions one minute apart.
struct History {
    at: Time,
    actions: Vec<Action>,
}

impl History {
    fn new(at: Time) -> History {
        let actions = Vec::new();
        History { at, actions }
    }

    fn put(&mut self, at: Time, exercise: &str, kind: Kind, concept: &str, counts_for: &str) {
        self.actions.push(Action {
            at,
            exercise: exercise.into(),
            kind,
            concept: concept.into(),
            counts_for: counts_for.into(),
        });
    }

    fn add(mut self, exercise: &str, kinds: &[Kind]) -> History {
        for kind in kinds {
            self.at += Duration::MINUTE;
            self.put(self.at, exercise, *kind, "", "");
        }
        self
    }

    fn reset(mut self, concept: &str) -> History {
        self.at += Duration::MINUTE;
        self.put(self.at, "", Kind::Reset, concept, "");
        self
    }

    fn review(&mut self, exercise: &str, counts_for: &str, at: Time, passed: bool) {
        let kind = match passed {
            true => Kind::ReviewPassed,
            false => Kind::ReviewFailed,
        };
        self.put(at, exercise, kind, "", counts_for);
    }
}

#[track_caller]
fn find<'a>(levels: &'a [Level], concept: &str) -> &'a Level {
    let found = levels.iter().find(|l| l.concept == concept);
    found.unwrap_or_else(|| panic!("{concept} is not on the map: {levels:?}"))
}

fn says(l: &Level, text: &str) -> bool {
    l.reasons.iter().any(|r| r.contains(text))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9
}

static NAMED: LazyLock<Vec<Concept>> = LazyLock::new(|| {
    concepts(&[
        ("variables", "Variables", "basics"),
        ("ownership", "Ownership", "memory"),
        ("lifetimes", "Lifetimes", "memory"),
        ("pointers", "Pointers", "memory"),
        ("threads", "Threads", "concurrency"),
    ])
});

static SHELF: LazyLock<Vec<Exercise>> = LazyLock::new(|| {
    let all: [(&str, &[&str]); 13] = [
        ("r/var1", &["variables"]),
        ("r/var2", &["variables"]),
        ("r/move1", &["ownership"]),
        ("r/move2", &["ownership"]),
        ("r/quiz1", &["ownership", "variables"]),
        ("r/life1", &["lifetimes"]),
        ("r/life2", &["lifetimes"]),
        ("r/move3", &["ownership"]),
        ("r/threads1", &["threads", "ownership"]),
        ("c/decl", &["variables"]),
        ("c/ptr1", &["pointers"]),
        ("c/ptr2", &["pointers", "lifetimes"]),
        ("c/dangling", &["pointers", "lifetimes"]),
    ];
    let exercise = |(id, concepts): (&str, &[&str])| {
        let (course, name, language) = match &id[..1] {
            "r" => ("r", "Rustlings", Language::Rust),
            _ => ("c", "Clings", Language::C),
        };
        Exercise {
            id: id.into(),
            course: course.into(),
            course_name: name.into(),
            language: Some(language),
            quiz: id == "r/quiz1",
            concepts: strings(concepts),
            ..Default::default()
        }
    };
    all.into_iter().map(exercise).collect()
});

static PAGES: LazyLock<Vec<Explainer>> = LazyLock::new(|| {
    let page = |(id, concepts): (&str, &[&str])| Explainer {
        id: id.into(),
        concepts: strings(concepts),
    };
    let all: [(&str, &[&str]); 3] = [
        ("lifetimes", &["lifetimes"]),
        ("threads", &["threads"]),
        ("ownership", &["ownership", "pointers"]),
    ];
    all.into_iter().map(page).collect()
});

fn profile(language: Language) -> Profile {
    Profile {
        language,
        ..Profile::fresh()
    }
}

/// From the whole shelf, with nothing known.
fn choice(language: Language) -> Choice<'static> {
    Choice {
        profile: profile(language),
        levels: Vec::new(),
        concepts: &NAMED,
        exercises: &SHELF,
        explainers: &PAGES,
        solved: HashSet::new(),
        reviews: BTreeMap::new(),
        now: start(),
    }
}

fn set(list: &[&str]) -> HashSet<String> {
    strings(list).into_iter().collect()
}

fn importance(list: &[(&str, i32)]) -> BTreeMap<String, i32> {
    list.iter().map(|(a, i)| ((*a).to_owned(), *i)).collect()
}

fn targets(list: &[Entry]) -> Vec<&str> {
    list.iter().map(|e| e.target.as_str()).collect()
}

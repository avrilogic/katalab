//! Today's list: what could be on it, and what of that fits into the day.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::{Concept, Language, Level, Profile, Review, Step, ago, due, gains};
use crate::kernel::Time;

/// What the list needs of an exercise.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Exercise {
    pub id: String,
    pub name: String,
    pub course: String,
    pub course_name: String,
    /// None where any language does: problems and system design.
    pub language: Option<Language>,
    /// It takes longer.
    pub quiz: bool,
    /// Overrides the usual estimate where it is not 0.
    pub minutes: i32,
    /// Keeps it out of reviews: only exercises in one language have a review mode so far.
    pub no_review: bool,
    /// The main one first.
    pub concepts: Vec<String>,
}

/// A page of the web app and the concepts it explains.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Explainer {
    pub id: String,
    pub concepts: Vec<String>,
}

/// What an entry leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    Exercise,
    Explainer,
}

names!(EntryKind {
    Exercise = "exercise",
    Explainer = "explainer",
});

/// Why an entry is on the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Start,
    Path,
    Gap,
    Explain,
    Stretch,
    More,
    /// A review.
    Again,
}

names!(Why {
    Start = "start",
    Path = "path",
    Gap = "gap",
    Explain = "explain",
    Stretch = "stretch",
    More = "more",
    Again = "review",
});

/// What has become of an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Open,
    Done,
    NotNow,
    Easy,
}

names!(State {
    Open = "open",
    Done = "done",
    NotNow = "not_now",
    Easy = "too_easy",
});

/// One line of today's list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub kind: EntryKind,
    pub target: String,
    pub why: Why,
    pub reason: String,
    pub concepts: Vec<String>,
    pub minutes: i32,
    pub state: State,
    /// Of a review: the exercise it counts for; empty otherwise.
    pub counts_for: String,
}

/// The minutes an entry is estimated at.
pub(super) const EXERCISE_MINUTES: i32 = 4;
pub(super) const QUIZ_MINUTES: i32 = 10;
const EXPLAINER_MINUTES: i32 = 6;
/// The fewest and most entries of a list.
const FEWEST: usize = 3;
pub(super) const MOST: usize = 6;

/// Everything the list is chosen from.
#[derive(Clone)]
pub struct Choice<'a> {
    pub profile: Profile,
    pub levels: Vec<Level>,
    pub concepts: &'a [Concept],
    /// In the order of their courses.
    pub exercises: &'a [Exercise],
    pub explainers: &'a [Explainer],
    pub solved: HashSet<String>,
    /// Of the solved exercises, and now to tell which are due.
    pub reviews: BTreeMap<String, Review>,
    pub now: Time,
}

/// The candidates so far, each target once.
#[derive(Default)]
struct List {
    entries: Vec<Entry>,
    seen: HashSet<String>,
}

impl List {
    fn add(&mut self, e: Entry) {
        if self.seen.insert(e.target.clone()) {
            self.entries.push(e);
        }
    }
}

fn exercise(e: &Exercise, why: Why, reason: String) -> Entry {
    let minutes = match e.minutes {
        1.. => e.minutes,
        _ if e.quiz => QUIZ_MINUTES,
        _ => EXERCISE_MINUTES,
    };
    Entry {
        kind: EntryKind::Exercise,
        target: e.id.clone(),
        why,
        reason,
        concepts: e.concepts.clone(),
        minutes,
        state: State::Open,
        counts_for: String::new(),
    }
}

fn explainer(x: &Explainer, why: Why, reason: String) -> Entry {
    Entry {
        kind: EntryKind::Explainer,
        target: x.id.clone(),
        why,
        reason,
        concepts: x.concepts.clone(),
        minutes: EXPLAINER_MINUTES,
        state: State::Open,
        counts_for: String::new(),
    }
}

/// Whether a list of concepts has this one: as its main one, or as another.
fn has(concepts: &[String], concept: &str, main: bool) -> bool {
    let at = concepts.iter().position(|k| k == concept);
    at.is_some_and(|at| (at == 0) == main)
}

impl<'a> Choice<'a> {
    fn concept(&self, id: &str) -> Option<&'a Concept> {
        self.concepts.iter().find(|k| k.id == id)
    }

    fn name<'b>(&self, concept: &'b str) -> &'b str
    where
        'a: 'b,
    {
        self.concept(concept).map_or(concept, |k| &k.name)
    }

    /// How much the area of a concept matters.
    fn importance(&self, concept: &str) -> i32 {
        let area = self.concept(concept).map_or("", |k| &k.area);
        self.profile.of(area)
    }

    /// Whether the main one of a list of concepts is in an area that matters at all.
    fn matters(&self, concepts: &[String]) -> bool {
        concepts.first().is_some_and(|k| self.importance(k) > 0)
    }

    /// In the chosen language, or in any.
    fn fits(&self, e: &Exercise) -> bool {
        let chosen = &self.profile.language;
        let fits = |l: &Language| *chosen == Language::Both || chosen == l;
        e.language.as_ref().is_none_or(fits)
    }

    /// Unsolved, in the chosen language, of an area that matters.
    fn open(&self, e: &Exercise) -> bool {
        !self.solved.contains(&e.id) && self.fits(e) && self.matters(&e.concepts)
    }

    fn courses(&self) -> Vec<&'a str> {
        let mut list = Vec::new();
        for e in self.exercises {
            if !list.contains(&e.course.as_str()) && self.fits(e) {
                list.push(e.course.as_str());
            }
        }
        list
    }

    /// Nothing known yet: the first exercises and one explainer about them.
    fn beginning(&self, list: &mut List) {
        // The courses of the chosen language first, those in any language after them; each
        // group takes turns.
        let mut groups: [Vec<Vec<&Exercise>>; 2] = Default::default();
        for course in self.courses() {
            let all = self.exercises.iter();
            let firsts = all.filter(|e| e.course == course && self.open(e));
            let firsts: Vec<&Exercise> = firsts.take(MOST).collect();
            let neutral = firsts.last().is_some_and(|e| e.language.is_none());
            groups[usize::from(neutral)].push(firsts);
        }
        let mut explained = false;
        for group in &groups {
            for i in 0..MOST {
                for e in group.iter().filter_map(|firsts| firsts.get(i)) {
                    let reason = format!("A good place to start in {}.", e.course_name);
                    list.add(exercise(e, Why::Start, reason));
                }
                if !explained && !list.entries.is_empty() {
                    self.first_look(list, &group.concat());
                    explained = true;
                }
            }
        }
        if !explained {
            self.first_look(list, &[]);
        }
    }

    /// An explainer about the concepts of the exercises, or the first one that matters.
    fn first_look(&self, list: &mut List, exercises: &[&Exercise]) {
        let nothing = HashSet::new();
        let mut concepts = exercises.iter().flat_map(|e| &e.concepts);
        let about = concepts.find_map(|k| self.explainer_about(k, &nothing));
        let any = || self.explainers.iter().find(|x| self.matters(&x.concepts));
        if let Some(x) = about.or_else(any) {
            let about = self.name(&x.concepts[0]).to_lowercase();
            let reason = format!("A first look at {about}, with something to try out.");
            list.add(explainer(x, Why::Start, reason));
        }
    }

    /// What is open of a course, from behind the last solved exercise on and round to it.
    fn ahead(&self, course: &str) -> Vec<&'a Exercise> {
        let mine = self.exercises.iter().filter(|e| e.course == course);
        let mine: Vec<&Exercise> = mine.collect();
        let last = mine.iter().rposition(|e| self.solved.contains(&e.id));
        let (before, after) = mine.split_at(last.map_or(0, |i| i + 1));
        let all = after.iter().chain(before).copied();
        all.filter(|e| self.open(e)).collect()
    }

    /// The review entries of today: the most important area first, then the longest due.
    fn due(&self) -> Vec<Entry> {
        let by_id: HashMap<&str, &Exercise> =
            self.exercises.iter().map(|e| (e.id.as_str(), e)).collect();
        let mut list = Vec::new();
        for r in due(&self.reviews, self.now) {
            let Some(&e) = by_id.get(r.exercise.as_str()) else {
                continue;
            };
            if !e.no_review && self.matters(&e.concepts) && self.fits(e) {
                list.push((r, e, self.importance(&e.concepts[0])));
            }
        }
        list.sort_by_key(|(_, _, importance)| std::cmp::Reverse(*importance));

        let mut out = Vec::new();
        let mut used: HashSet<String> = HashSet::new();
        for (r, e, _) in list {
            let name = match e.name.as_str() {
                "" => e.id.rsplit('/').next().unwrap_or_default(),
                name => name,
            };
            // Once it was reviewed itself, a sibling of the same concept may come instead,
            // so that nobody learns one answer by heart.
            let fresh = |s: &&Exercise| {
                let review = self.reviews.get(&s.id);
                let fresh = review.filter(|r| r.passed + r.failed == 0 && r.due > self.now);
                fresh.is_some()
                    && s.id != e.id
                    && !s.no_review
                    && !used.contains(&s.id)
                    && s.concepts.first() == e.concepts.first()
                    && s.language == e.language
            };
            let reviewed = r.passed + r.failed > 0;
            let sibling = self.exercises.iter().filter(|_| reviewed).find(fresh);
            let mut entry = match sibling {
                Some(s) => {
                    let about = self.name(&e.concepts[0]).to_lowercase();
                    let reason = format!("Instead of {name} once more, another one on {about}.");
                    exercise(s, Why::Again, reason)
                }
                None => {
                    let since = ago(r.last.unwrap_or(r.solved), self.now);
                    let reason =
                        format!("You solved {name} {since}; time to see whether it stays.");
                    exercise(e, Why::Again, reason)
                }
            };
            entry.counts_for = e.id.clone();
            used.insert(entry.target.clone());
            out.push(entry);
        }
        out
    }

    /// The first reason of a concept's level, or nothing.
    fn why(&self, concept: &str) -> &str {
        let of = self.levels.iter().filter(|l| l.concept == concept);
        let first = of.filter_map(|l| l.reasons.first()).next();
        first.map_or("", |r| r)
    }

    /// The first open exercise of a concept, preferring those where it is the main one; with
    /// `last`, the furthest.
    fn first(&self, concept: &str, last: bool) -> Option<&'a Exercise> {
        [true, false].into_iter().find_map(|main| {
            let fits = |e: &&Exercise| has(&e.concepts, concept, main) && self.open(e);
            match last {
                true => self.exercises.iter().rfind(fits),
                false => self.exercises.iter().find(fits),
            }
        })
    }

    /// An explainer of a concept that is not on the list, one about it first.
    fn explainer_about(&self, concept: &str, seen: &HashSet<String>) -> Option<&'a Explainer> {
        [true, false].into_iter().find_map(|main| {
            self.explainers.iter().find(|x| {
                has(&x.concepts, concept, main)
                    && !seen.contains(&x.id)
                    && self.matters(&x.concepts)
            })
        })
    }
}

/// Every entry that could be on today's list, the most fitting first, each target once
/// (FR-008).
pub fn candidates(c: &Choice) -> Vec<Entry> {
    let mut list = List::default();

    // Due reviews first.
    for e in c.due() {
        list.add(e);
    }

    if c.levels.is_empty() && !c.exercises.iter().any(|e| c.solved.contains(&e.id)) {
        c.beginning(&mut list);
        return list.entries;
    }

    // The next step of each course.
    let ahead: Vec<_> = c.courses().into_iter().map(|id| c.ahead(id)).collect();
    for e in ahead.iter().filter_map(|open| open.first()) {
        let reason = format!("The next step in {}.", e.course_name);
        list.add(exercise(e, Why::Path, reason));
    }

    // Where the member can gain most.
    let areas = c.concepts.iter().map(|k| &k.area);
    let importance = areas.map(|a| (a.clone(), c.profile.of(a))).collect();
    for concept in gains(&c.levels, c.concepts, &importance) {
        if let Some(e) = c.first(&concept, false) {
            let (name, why) = (c.name(&concept), c.why(&concept));
            let reason = format!("{name} is where you can gain most. {why}");
            list.add(exercise(e, Why::Gap, reason));
        }
    }

    // An explainer about the weakest concept that matters.
    let mut weak: Vec<&Level> = c.levels.iter().collect();
    weak.sort_by(|a, b| a.value.total_cmp(&b.value));
    for l in weak {
        if !matches!(l.step, Step::New | Step::Learning) || c.importance(&l.concept) == 0 {
            continue;
        }
        if let Some(x) = c.explainer_about(&l.concept, &list.seen) {
            let name = c.name(&l.concept);
            let reason = format!("{name} is still weak; this page shows it step by step.");
            list.add(explainer(x, Why::Explain, reason));
            break;
        }
    }

    // A step beyond: the furthest exercise of a concept the member is solid in.
    let mut strong: Vec<(i32, &Level)> = c
        .levels
        .iter()
        .map(|l| (c.importance(&l.concept), l))
        .collect();
    strong.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.value.total_cmp(&a.1.value)));
    for (importance, l) in strong {
        if !matches!(l.step, Step::Solid | Step::Mastered) || importance == 0 {
            continue;
        }
        let furthest = c.first(&l.concept, true);
        let furthest = furthest.filter(|e| !list.seen.contains(&e.id));
        if let Some(e) = furthest.filter(|e| e.concepts[0] == l.concept) {
            let name = c.name(&l.concept).to_lowercase();
            let reason = format!("You are solid in {name}; this one goes further.");
            list.add(exercise(e, Why::Stretch, reason));
            break;
        }
    }

    // Then further along each course.
    for i in 1..MOST {
        for e in ahead.iter().filter_map(|open| open.get(i)) {
            let reason = format!("Further along in {}.", e.course_name);
            list.add(exercise(e, Why::Path, reason));
        }
    }
    list.entries
}

/// The first candidate that is not on the list.
pub fn next(candidates: &[Entry], have: &[Entry]) -> Option<Entry> {
    let mut candidates = candidates.iter();
    let new = candidates.find(|e| !have.iter().any(|h| h.target == e.target));
    new.cloned()
}

/// Takes candidates for a list that already has some entries: while it has fewer than three,
/// or while they fit into the minutes, at most six. So the sum stays within one entry of the
/// minutes (FR-010).
pub fn pick(candidates: &[Entry], minutes: i32, have: &[Entry]) -> Vec<Entry> {
    let mut taken: HashSet<&str> = have.iter().map(|e| e.target.as_str()).collect();
    let counts = |e: &&Entry| matches!(e.state, State::Open | State::Done);
    let counted: Vec<&Entry> = have.iter().filter(counts).collect();
    let (mut count, mut sum) = (
        counted.len(),
        counted.iter().map(|e| e.minutes).sum::<i32>(),
    );
    let reviews = counted.iter().filter(|e| e.why == Why::Again);
    let mut reviews: i32 = reviews.map(|e| e.minutes).sum();

    let mut out = Vec::new();
    for e in candidates {
        if count >= MOST {
            break;
        }
        if taken.contains(e.target.as_str()) || (count >= FEWEST && sum + e.minutes > minutes) {
            continue;
        }
        // Reviews take half of the time at most (story 5, scenario 4).
        let again = e.why == Why::Again;
        if again && reviews + e.minutes > (minutes / 2).max(EXERCISE_MINUTES) {
            continue;
        }
        taken.insert(&e.target);
        out.push(e.clone());
        count += 1;
        sum += e.minutes;
        if again {
            reviews += e.minutes;
        }
    }
    out
}

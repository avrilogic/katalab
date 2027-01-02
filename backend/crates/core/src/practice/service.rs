use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;
use std::sync::Arc;

use super::{
    Action, Catalogue, Choice, Concept, Day, EntryKind, Facts, Kind, Level, Profile, Progress,
    State, Store, Why, candidates, check_day, check_intervals, gains, map, next, pick, reviews,
    streak,
};
use crate::kernel::{self, Actor, Clock, Error, Result, Time, refusal};

/// The use cases of the concept map.
pub struct Service {
    pub store: Arc<dyn Store>,
    pub catalogue: Arc<dyn Catalogue>,
    pub progress: Arc<dyn Progress>,
    pub now: Clock,
}

/// The concept map of a member.
#[derive(Clone, Debug, PartialEq)]
pub struct Overview {
    pub levels: Vec<Level>,
    /// Where the member can gain most.
    pub gains: Vec<String>,
}

/// A day's list with what it was sized for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub day: Day,
    pub minutes: i32,
    /// 0 when the member has switched it off.
    pub streak: i32,
    pub done_today: bool,
}

/// What is known of a member.
struct Known {
    profile: Profile,
    intervals: Vec<i32>,
    actions: Vec<Action>,
    solved: BTreeMap<String, Time>,
}

fn members_only(actor: &Actor, what: &str) -> Result<()> {
    if actor.guest {
        let msg = format!("{what} is for members; please sign in");
        return Err(refusal(kernel::Kind::Unauthenticated, msg));
    }
    Ok(())
}

fn missing(msg: String) -> Error {
    refusal(kernel::Kind::NotFound, msg)
}

impl Service {
    pub fn new(
        store: Arc<dyn Store>,
        catalogue: Arc<dyn Catalogue>,
        progress: Arc<dyn Progress>,
        now: Clock,
    ) -> Service {
        Service {
            store,
            catalogue,
            progress,
            now,
        }
    }

    fn action(&self, kind: Kind, exercise: &str) -> Action {
        Action {
            at: (self.now)(),
            exercise: exercise.to_owned(),
            kind,
            concept: String::new(),
            counts_for: String::new(),
        }
    }

    /// Keeps an action of a member; guests leave nothing.
    async fn record(&self, actor: &Actor, a: Action) -> Result<()> {
        if actor.guest {
            return Ok(());
        }
        self.store.record(actor, &a).await
    }

    /// Notes a finished run.
    pub async fn ran(&self, actor: &Actor, exercise: &str, passed: bool) -> Result<()> {
        let kind = match passed {
            true => Kind::RunPassed,
            false => Kind::RunFailed,
        };
        self.record(actor, self.action(kind, exercise)).await
    }

    /// Notes a question to the tutor that was paid for.
    pub async fn asked(&self, actor: &Actor, exercise: &str) -> Result<()> {
        let asked = self.action(Kind::Tutor, exercise);
        self.record(actor, asked).await
    }

    /// Notes that the hint of an exercise was opened.
    pub async fn hinted(&self, actor: &Actor, exercise: &str) -> Result<()> {
        if !self.catalogue.exists(exercise) {
            return Err(missing(format!("there is no exercise {exercise:?}")));
        }
        self.record(actor, self.action(Kind::Hint, exercise)).await
    }

    /// Lets a concept, or with "" the whole map, start again.
    pub async fn reset(&self, actor: &Actor, concept: &str) -> Result<()> {
        let known = |c: &Concept| c.id == concept;
        if !concept.is_empty() && !self.catalogue.concepts().iter().any(known) {
            return Err(missing(format!("there is no concept {concept:?}")));
        }
        let mut reset = self.action(Kind::Reset, "");
        reset.concept = concept.to_owned();
        self.record(actor, reset).await
    }

    /// Reads what a map and a list are made of. Actions and solutions move to the exercises
    /// they count for: a problem solved in two languages is one problem, solved when it was
    /// solved first. The stored actions keep what was run.
    async fn known(&self, actor: &Actor) -> Result<Known> {
        let mut actions = self.store.actions(actor).await?;
        let by_work = self.progress.solved(actor).await?;
        let profile = self.store.profile(actor).await?;
        let intervals = self.store.intervals().await?;
        for a in &mut actions {
            a.exercise = self.catalogue.counts_for(&a.exercise).to_owned();
            a.counts_for = self.catalogue.counts_for(&a.counts_for).to_owned();
        }
        let mut solved = BTreeMap::new();
        for (id, at) in by_work {
            let id = self.catalogue.counts_for(&id).to_owned();
            let first = solved.entry(id).or_insert(at);
            *first = at.min(*first);
        }
        Ok(Known {
            profile,
            intervals,
            actions,
            solved,
        })
    }

    fn facts<'a>(&'a self, k: &'a Known) -> Facts<'a> {
        Facts {
            actions: &k.actions,
            solved: &k.solved,
            tags: self.catalogue.tags(),
            concepts: self.catalogue.concepts(),
            intervals: &k.intervals,
        }
    }

    /// The concept map of the actor.
    pub async fn map(&self, actor: &Actor) -> Result<Overview> {
        members_only(actor, "the concept map")?;
        let k = self.known(actor).await?;
        let levels = map(&self.facts(&k), (self.now)());
        let gains = gains(&levels, self.catalogue.concepts(), &k.profile.importance);
        Ok(Overview { levels, gains })
    }

    /// What matters to the actor.
    pub async fn profile(&self, actor: &Actor) -> Result<Profile> {
        members_only(actor, "the profile")?;
        self.store.profile(actor).await
    }

    /// Keeps a profile; its version is the one it is based on.
    pub async fn save_profile(&self, actor: &Actor, p: &Profile) -> Result<i64> {
        members_only(actor, "the profile")?;
        p.check(self.catalogue.areas())?;
        self.store.save_profile(actor, p).await
    }

    /// Gathers what a list is chosen from, with the actions it came from.
    async fn choice(&self, actor: &Actor) -> Result<(Choice<'_>, Vec<Action>)> {
        let k = self.known(actor).await?;
        let (facts, now) = (self.facts(&k), (self.now)());
        let c = Choice {
            levels: map(&facts, now),
            reviews: reviews(&facts),
            profile: k.profile,
            concepts: self.catalogue.concepts(),
            exercises: self.catalogue.exercises(),
            explainers: self.catalogue.explainers(),
            solved: k.solved.into_keys().collect::<HashSet<_>>(),
            now,
        };
        Ok((c, k.actions))
    }

    /// The actor's list of a day: chosen at the first look, then the same until the profile
    /// changes (FR-009).
    pub async fn today(&self, actor: &Actor, day: &str) -> Result<Listed> {
        members_only(actor, "For You")?;
        check_day(day, (self.now)())?;
        // Another device may make the same list at the same moment; then its list is read.
        let mut tries = 0;
        loop {
            tries += 1;
            let (c, actions) = self.choice(actor).await?;
            let (minutes, key) = (c.profile.minutes, c.profile.key());
            let d = match self.store.day(actor, day).await? {
                None => {
                    let first = pick(&candidates(&c), minutes, &[]);
                    Day::new(day, first, key, (self.now)())
                }
                Some(mut d) => {
                    d.tick(&c.solved, &actions);
                    if d.stale(key) {
                        d.refresh(pick(&candidates(&c), minutes, &d.kept()), key);
                    }
                    d
                }
            };
            let d = match d.changed() {
                true => self.store.save_day(actor, &d).await,
                false => Ok(d),
            };
            let d = match d {
                Err(e) if e.is(kernel::Kind::Conflict) && tries < 5 => continue,
                d => d?,
            };
            let streak = match c.profile.streak {
                true => self.streak(actor, &d).await?,
                false => 0,
            };
            return Ok(Listed {
                minutes,
                streak,
                done_today: d.finished(),
                day: d,
            });
        }
    }

    /// Counts the days in a row with the list done, today's included.
    async fn streak(&self, actor: &Actor, today: &Day) -> Result<i32> {
        let days = self.store.days(actor).await?.into_iter();
        let done = days.map(|d| (d.day.clone(), Day::restore(d).finished()));
        let mut done: BTreeMap<String, bool> = done.collect();
        let day = &today.data().day;
        done.insert(day.clone(), today.finished());
        Ok(streak(&done, day))
    }

    /// Takes entry `i` of a day's list off it, or ticks it as done. "Too easy" also counts
    /// for the concepts of the exercise. `to` is none if what the caller named is no state.
    pub async fn change_entry(
        &self,
        actor: &Actor,
        day: &str,
        i: i32,
        to: Option<State>,
        version: i64,
    ) -> Result<Listed> {
        let mut l = self.today(actor, day).await?;
        l.day.change(i, to, version)?;
        l.day = self.store.save_day(actor, &l.day).await?;
        l.done_today = l.day.finished();
        let entry = usize::try_from(i).ok();
        let entry = entry.and_then(|i| l.day.data().entries.get(i));
        if let Some(e) = entry.filter(|_| to == Some(State::Easy)) {
            let action = match e.why {
                // A review that is too easy is a review passed.
                Why::Again => Action {
                    counts_for: e.counts_for.clone(),
                    ..self.action(Kind::ReviewPassed, &e.target)
                },
                _ => self.action(Kind::TooEasy, &e.target),
            };
            self.record(actor, action).await?;
        }
        Ok(l)
    }

    /// Adds one entry to a day's list.
    pub async fn more(&self, actor: &Actor, day: &str, version: i64) -> Result<Listed> {
        let mut l = self.today(actor, day).await?;
        let (c, _) = self.choice(actor).await?;
        let Some(next) = next(&candidates(&c), &l.day.data().entries) else {
            let msg = "there is nothing more for today; everything that fits is done";
            return Err(refusal(kernel::Kind::Precondition, msg));
        };
        l.day.add(next, version)?;
        l.day = self.store.save_day(actor, &l.day).await?;
        Ok(l)
    }

    /// Notes a review run of `exercise`, made for the review of another one or the same
    /// (story 5). It touches neither saved work nor what is solved; that is the wiring's
    /// part.
    pub async fn reviewed(
        &self,
        actor: &Actor,
        exercise: &str,
        review_for: &str,
        passed: bool,
    ) -> Result<()> {
        if !self.catalogue.exists(exercise) || !self.catalogue.exists(review_for) {
            let msg = format!("there is no exercise {review_for:?} to review");
            return Err(missing(msg));
        }
        let kind = match passed {
            true => Kind::ReviewPassed,
            false => Kind::ReviewFailed,
        };
        let mut review = self.action(kind, exercise);
        review.counts_for = review_for.to_owned();
        self.record(actor, review).await
    }

    /// The review intervals, for admins.
    pub async fn intervals(&self, actor: &Actor) -> Result<Vec<i32>> {
        actor.manages()?;
        self.store.intervals().await
    }

    /// Changes the review intervals.
    pub async fn save_intervals(&self, actor: &Actor, list: &[i32]) -> Result<()> {
        actor.manages()?;
        check_intervals(list)?;
        self.store.save_intervals(list).await
    }

    /// What the tutor gets on For You (story 6): the concept map, what matters and the
    /// latest list, as text. Nothing else about the person.
    pub async fn coach(&self, actor: &Actor) -> Result<String> {
        let o = self.map(actor).await?;
        let p = self.store.profile(actor).await?;
        let days = self.store.days(actor).await?;
        let concepts = self.catalogue.concepts().iter();
        let names: HashMap<&str, &str> = concepts.map(|k| (&*k.id, &*k.name)).collect();
        let name = |concept: &str| names.get(concept).copied().unwrap_or_default();

        let mut b = "What matters, from 0 (not at all) to 4 (very):".to_owned();
        for a in self.catalogue.areas() {
            write!(b, " {a} {};", p.of(a))?;
        }
        let (minutes, language) = (p.minutes, p.language.as_str());
        write!(b, " {minutes} minutes a day; language: {language}.\n\n")?;
        b.push_str("Concept map (touched concepts only):\n");
        for l in &o.levels {
            let (id, name) = (&l.concept, name(&l.concept));
            let (step, certainty) = (l.step.as_str(), l.certainty.as_str());
            let fading = if l.fading { ", fading" } else { "" };
            let reasons = l.reasons.join(" ");
            writeln!(
                b,
                "- [{name}](/concepts/{id}): {step}, certainty {certainty}{fading}. {reasons}"
            )?;
        }
        if o.levels.is_empty() {
            b.push_str("- nothing yet\n");
        }
        b.push_str("\nWhere to gain most:");
        for g in &o.gains {
            write!(b, " {};", name(g))?;
        }
        b.push_str("\n\nToday's list:\n");
        let exercises = self.catalogue.exercises().iter();
        let names: HashMap<&str, &str> = exercises.map(|e| (&*e.id, &*e.name)).collect();
        for e in days.last().iter().flat_map(|d| &d.entries) {
            if !matches!(e.state, State::Open | State::Done) {
                continue;
            }
            let (id, why, state) = (&e.target, e.why.as_str(), e.state.as_str());
            let link = match e.kind {
                EntryKind::Explainer => format!("[explainer {id}](/explained/{id})"),
                EntryKind::Exercise => {
                    let name = names.get(id.as_str()).copied().unwrap_or_default();
                    format!("[{name}](/{id})")
                }
            };
            writeln!(b, "- {link}, {why}, {state}: {}", e.reason)?;
        }
        Ok(b)
    }
}

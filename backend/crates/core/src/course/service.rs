//! The use cases of learning.

use std::collections::HashMap;
use std::sync::Arc;

use super::*;
use crate::kernel::{Actor, Clock, Doing, Kind, Result, Time, refusal};

/// The languages a problem can have, as the page lists them.
const LANGUAGES: [&str; 5] = ["rust", "c", "go", "python", "cpp"];

/// How often a work is read again after somebody else has changed it.
const TRIES: usize = 5;

/// What another module does for this one; `app` puts it in. The String is the exercise.
pub type CanReview = Arc<dyn Fn(Actor) -> Doing<Result<bool>> + Send + Sync>;
pub type Languages = Arc<dyn Fn() -> Doing<Vec<String>> + Send + Sync>;
pub type Completed = Arc<dyn Fn(Actor, String) -> Doing<()> + Send + Sync>;

/// Holds the use cases.
pub struct Service {
    pub store: Arc<dyn Store>,
    pub catalogue: Arc<dyn Catalogue>,
    pub now: Clock,
    /// None: the other pages learn of a change when they load again.
    pub announcer: Option<Arc<dyn Announcer>>,
    /// Tells whether the tutor can review a design of the actor now. None: no design task is
    /// reviewed and a learner's own tick completes it.
    pub can_review: Option<CanReview>,
    /// Names the languages the runners check now; a problem is offered in those only. None:
    /// in all.
    pub languages: Option<Languages>,
    /// Is told when a lesson or a design task is done for the first time, which counts like a
    /// passed run elsewhere.
    pub completed: Option<Completed>,
}

/// Every course with the actor's progress.
#[derive(Clone, Debug, Default)]
pub struct Overview<'a> {
    pub courses: Vec<&'a Course>,
    /// By the id of an exercise; for a problem, by that of its summary.
    pub states: HashMap<&'a str, State>,
    /// For each course, the exercise to go on with; none for a course that is solved
    /// completely.
    pub proceed: HashMap<&'a str, &'a str>,
    /// The course the actor worked on last; empty for a new one.
    pub latest: &'a str,
    /// Of the problems courses, as far as the runners check them.
    pub languages: HashMap<&'a str, Vec<String>>,
    pub areas: &'a [Area],
    /// Those the exercises name.
    pub concepts: &'a [Concept],
    pub explainers: &'a [Explainer],
}

impl Service {
    /// The service without any hooks.
    pub fn new(store: Arc<dyn Store>, catalogue: Arc<dyn Catalogue>, now: Clock) -> Service {
        Service {
            store,
            catalogue,
            now,
            announcer: None,
            can_review: None,
            languages: None,
            completed: None,
        }
    }

    /// Filters the languages of a problem by what the runners check.
    async fn available(&self, mut all: Vec<String>) -> Vec<String> {
        if let Some(languages) = &self.languages {
            let now = languages().await;
            all.retain(|l| now.contains(l));
        }
        all
    }

    /// Has the store keep `w` and tells the other pages.
    async fn keep(&self, actor: &Actor, w: &Work) -> Result<Work> {
        let w = self.store.save(actor, w).await?;
        if let Some(announcer) = self.announcer.as_ref().filter(|_| !actor.guest) {
            announcer.changed(actor, &w);
        }
        Ok(w)
    }

    /// All courses with the progress of the actor.
    pub async fn overview(&self, actor: &Actor) -> Result<Overview<'_>> {
        let works = self.store.list(actor).await?;
        let (areas, concepts) = self.catalogue.concepts();
        let mut o = Overview {
            courses: self.catalogue.courses().iter().collect(),
            areas,
            concepts,
            explainers: self.catalogue.explainers(),
            ..Overview::default()
        };
        // The assembly course comes once a runner checks assembly (spec 011); the older
        // courses stay listed while no runner answers.
        if let Some(languages) = &self.languages
            && !languages().await.iter().any(|l| l == "asm")
        {
            o.courses.retain(|c| c.language != "asm");
        }
        for c in o.courses.iter().filter(|c| c.kind == "problems") {
            let all = LANGUAGES.map(String::from).to_vec();
            o.languages.insert(&c.id, self.available(all).await);
        }
        let mut latest: Option<Time> = None;
        for &c in &o.courses {
            let list: Vec<&Exercise> = c.lessons.iter().flat_map(|l| &l.exercises).collect();
            let (mut last, mut at) = (None, None);
            for (i, e) in list.iter().enumerate() {
                let (state, changed) = progress(&works, c, e);
                o.states.insert(&e.id, state);
                if changed.is_some() && changed >= at {
                    (last, at) = (Some(i), changed);
                }
            }
            if last.is_some() && at >= latest {
                (o.latest, latest) = (&c.id, at);
            }
            if let Some(next) = proceed(&list, &o.states, last) {
                o.proceed.insert(&c.id, next);
            }
        }
        Ok(o)
    }

    /// An exercise and what the actor has for it. A problem names only the languages the
    /// runners check now.
    pub async fn open(&self, actor: &Actor, id: &str) -> Result<(Exercise, Work)> {
        let Some(mut e) = self.catalogue.exercise(id).cloned() else {
            let msg = format!("there is no exercise {id:?}");
            return Err(refusal(Kind::NotFound, msg));
        };
        if let Some(p) = &mut e.problem {
            p.languages = self.available(std::mem::take(&mut p.languages)).await;
        }
        let w = self.store.get(actor, &e).await?;
        Ok((e, w))
    }

    /// Keeps a source text. `version` is the one it is based on.
    pub async fn save(&self, actor: &Actor, id: &str, source: &str, version: i64) -> Result<Work> {
        if actor.guest {
            let msg = "the code of guests stays in their browser";
            return Err(refusal(Kind::Precondition, msg));
        }
        let (_, mut w) = self.open(actor, id).await?;
        if w.data().version == version && w.data().source == source {
            return Ok(w);
        }
        w.write(source, version, (self.now)())?;
        self.keep(actor, &w).await
    }

    /// Changes a work and keeps it, and reports whether that was its first success: if it was
    /// not, nothing is kept. The page may save at the same moment; then the work is read
    /// again.
    async fn succeed(
        &self,
        actor: &Actor,
        id: &str,
        change: impl Fn(&Exercise, &mut Work, Time) -> Result<bool>,
    ) -> Result<(Work, bool)> {
        let mut tries = 0;
        loop {
            tries += 1;
            let (e, mut w) = self.open(actor, id).await?;
            if !change(&e, &mut w, (self.now)())? {
                return Ok((w, false));
            }
            match self.keep(actor, &w).await {
                Err(e) if e.is(Kind::Conflict) && tries < TRIES => {}
                kept => return Ok((kept?, true)),
            }
        }
    }

    /// Passes a first completion on.
    async fn done(&self, actor: &Actor, id: &str, (w, first): (Work, bool)) -> Work {
        if let Some(completed) = self.completed.as_ref().filter(|_| first) {
            completed(actor.clone(), id.to_owned()).await;
        }
        w
    }

    /// Notes that the actor's code has passed its run.
    pub async fn solved(&self, actor: &Actor, id: &str) -> Result<()> {
        let change = |_: &Exercise, w: &mut Work, now| Ok(w.solve(now));
        self.succeed(actor, id, change).await.map(drop)
    }

    /// Solves a lesson whose checks the actor has all answered right; the page has checked
    /// them already, this checks again.
    pub async fn complete_lesson(
        &self,
        actor: &Actor,
        id: &str,
        answers: &HashMap<String, Answer>,
    ) -> Result<Work> {
        let change = |e: &Exercise, w: &mut Work, now| match &e.lesson {
            Some(l) => w.complete(l, answers, now),
            None => Err(refusal(Kind::Invalid, format!("{id:?} is not a lesson"))),
        };
        let changed = self.succeed(actor, id, change).await?;
        Ok(self.done(actor, id, changed).await)
    }

    /// Completes a design task by the actor's own word, which counts only where the tutor
    /// cannot review it.
    pub async fn tick_design(&self, actor: &Actor, id: &str) -> Result<Work> {
        let can = match &self.can_review {
            Some(can_review) if !actor.guest => can_review(actor.clone()).await?,
            _ => false,
        };
        let change = |e: &Exercise, w: &mut Work, now| match &e.task {
            Some(_) => w.tick(can, now),
            None => Err(no_task(id)),
        };
        let changed = self.succeed(actor, id, change).await?;
        Ok(self.done(actor, id, changed).await)
    }

    /// The example design and the rubric of a task, once the actor has done it or submits a
    /// design of their own.
    pub async fn design_example(
        &self,
        actor: &Actor,
        id: &str,
        submitted: &str,
    ) -> Result<(String, Vec<RubricPoint>)> {
        let (e, w) = self.open(actor, id).await?;
        let task = e.task.ok_or_else(|| no_task(id))?;
        Ok((w.example(&task, submitted)?, task.rubric))
    }

    /// Moves what a guest has solved into the actor's account and returns how much it was.
    pub async fn adopt(&self, actor: &Actor, guest: &Actor) -> Result<usize> {
        if !guest.guest || guest.id.is_nil() {
            return Ok(0);
        }
        let works = self.store.list(guest).await?;
        for id in works.keys() {
            match self.solved(actor, id).await {
                // An exercise that no longer exists is no loss.
                Err(e) if e.is(Kind::NotFound) => {}
                done => done?,
            }
        }
        self.store.forget_guest(guest).await?;
        Ok(works.len())
    }

    /// The model solution, and for a problem the explanation of its idea.
    pub async fn solution(&self, actor: &Actor, id: &str) -> Result<(String, String)> {
        let (e, w) = self.open(actor, id).await?;
        let source = w.solution(&e)?;
        let explanation = e.problem.map(|p| p.explanation).unwrap_or_default();
        Ok((source, explanation))
    }

    /// The languages in which the actor has solved a problem, also those that no runner
    /// checks now.
    pub async fn solved_in(&self, actor: &Actor, id: &str) -> Result<Vec<String>> {
        let e = self.catalogue.exercise(id);
        let Some(p) = e.and_then(|e| e.problem.as_ref()) else {
            return Ok(Vec::new());
        };
        let works = self.store.list(actor).await?;
        let course = id.split('/').next().unwrap_or_default();
        let solved = |l: &&String| {
            let work = works.get(&p.variant(course, l));
            work.is_some_and(|d| d.solved_at.is_some())
        };
        Ok(p.languages.iter().filter(solved).cloned().collect())
    }
}

fn no_task(id: &str) -> crate::kernel::Error {
    refusal(Kind::Invalid, format!("{id:?} is not a design task"))
}

/// How far an exercise is, and when it was changed last. A problem counts once, solved in any
/// language (FR-012).
fn progress(works: &HashMap<String, Data>, c: &Course, e: &Exercise) -> (State, Option<Time>) {
    let Some(p) = &e.problem else {
        let Some(w) = works.get(&e.id) else {
            return (State::Untouched, None);
        };
        return (w.state_for(&e.source), w.changed_at);
    };
    let (mut state, mut changed) = (State::Untouched, None);
    for l in &p.languages {
        let Some(w) = works.get(&p.variant(&c.id, l)) else {
            continue;
        };
        match w.state_for("") {
            State::Solved => state = State::Solved,
            State::Started if state != State::Solved => state = State::Started,
            _ => {}
        }
        changed = changed.max(w.changed_at);
    }
    (state, changed)
}

/// The exercise worked on last, or if that is solved the next unsolved one after it, or the
/// first unsolved one.
pub(super) fn proceed<'a>(
    list: &[&'a Exercise],
    states: &HashMap<&str, State>,
    last: Option<usize>,
) -> Option<&'a str> {
    let (before, after) = list.split_at(last.unwrap_or(0));
    let mut round = after.iter().chain(before);
    let next = round.find(|e| states.get(e.id.as_str()) != Some(&State::Solved));
    next.map(|e| e.id.as_str())
}

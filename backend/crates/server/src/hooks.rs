//! What one module tells another. Each of them says what happened or what it needs; who
//! hears it or has it is put together here.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::{Arc, OnceLock};

use katalab_core::kernel::{Actor, Result, Time, Uuid, async_trait, fault};
use katalab_core::{course, live, practice, report, run, tutor};

use crate::news::News;
use crate::seal::Sealer;

/// Passes the changes of a course on to the pages of the account.
pub struct Announcer(pub live::Hub);

impl course::Announcer for Announcer {
    fn changed(&self, actor: &Actor, w: &course::Work) {
        let d = w.data();
        let work = live::Work {
            exercise: d.exercise_id.clone(),
            source: d.source.clone(),
            version: d.version,
            state: w.state().as_str().to_owned(),
            changed_at: d.changed_at,
        };
        self.0.publish(actor.id, live::Event::Work(work));
    }
}

/// The courses. Runs and the tutor are told to them, and they ask both, so they come last.
#[derive(Clone, Default)]
pub struct Courses(pub Arc<OnceLock<Arc<course::Service>>>);

impl Courses {
    pub async fn solved(&self, actor: &Actor, exercise: &str) -> Result<()> {
        let there = self
            .0
            .get()
            .ok_or_else(|| fault("the service has not started yet"))?;
        there.solved(actor, exercise).await
    }
}

/// Passes a finished run on: a success to the courses, every run of a member to the concept
/// map. The map is not worth failing a run for.
pub struct Recorder {
    pub courses: Courses,
    pub practise: Arc<practice::Service>,
}

#[async_trait]
impl run::Recorder for Recorder {
    async fn ran(
        &self,
        actor: &Actor,
        exercise: &str,
        solved: bool,
        review_for: &str,
    ) -> Result<()> {
        // A review runs on a copy: it counts for the map and solves nothing (FR-011). Guests
        // have no reviews.
        if !review_for.is_empty() && !actor.guest {
            let noted = self.practise.reviewed(actor, exercise, review_for, solved);
            if let Err(e) = noted.await {
                tracing::error!(error = %e, "noting a review for the concept map");
            }
            return Ok(());
        }
        if let Err(e) = self.practise.ran(actor, exercise, solved).await {
            tracing::error!(error = %e, "noting a run for the concept map");
        }
        match solved {
            true => self.courses.solved(actor, exercise).await,
            false => Ok(()),
        }
    }
}

/// Tells the concept map what an account has solved.
pub struct Progress(pub Arc<dyn course::Store>);

#[async_trait]
impl practice::Progress for Progress {
    async fn solved(&self, actor: &Actor) -> Result<BTreeMap<String, Time>> {
        let works = self.0.list(actor).await?.into_iter();
        Ok(works
            .filter_map(|(id, w)| Some((id, w.solved_at?)))
            .collect())
    }
}

/// The courses as the tutor knows them: without solutions.
pub struct Exercises(pub Arc<dyn course::Catalogue>);

impl tutor::Catalogue for Exercises {
    fn exercise(&self, id: &str) -> Option<tutor::Exercise> {
        let e = self.0.exercise(id)?.clone();
        Some(tutor::Exercise {
            id: e.id,
            name: e.name,
            language: e.language,
            description: e.description,
            hint: e.hint,
            intro: e.intro,
            source: e.source,
            design: e.task.map(design),
        })
    }
}

/// Without the example.
fn design(t: course::DesignTask) -> tutor::Design {
    let mut requirements = String::new();
    for r in &t.functional {
        let _ = writeln!(requirements, "- functional: {r}");
    }
    for r in &t.non_functional {
        let _ = writeln!(requirements, "- non-functional: {r}");
    }
    let steps = t.steps.into_iter().map(|s| tutor::Step {
        id: s.id,
        title: s.title,
    });
    let rubric = t.rubric.into_iter().map(|p| tutor::Point {
        id: p.id,
        text: p.text,
        must: p.must,
        lesson: p.lesson,
    });
    tutor::Design {
        product: t.product,
        requirements,
        steps: steps.collect(),
        rubric: rubric.collect(),
        max_boxes: t.max_boxes,
        max_arrows: t.max_arrows,
    }
}

#[async_trait]
impl report::News for News {
    async fn answered(&self, account: Uuid, u: &report::Update) -> Result<()> {
        self.answered(account, u.cursor, u.number.into(), &u.text)
            .await
    }
}

#[async_trait]
impl tutor::News for News {
    async fn budget_low(&self) {
        self.budget_low().await;
    }
}

/// The tutor has a change run in the sandboxes before it shows it.
pub struct Checker(pub Arc<run::Service>);

#[async_trait]
impl tutor::Checker for Checker {
    async fn passes(
        &self,
        actor: &Actor,
        address: &str,
        exercise: &str,
        source: &str,
    ) -> Result<bool> {
        self.0.passes(actor, address, exercise, source).await
    }
}

impl tutor::Sealer for Sealer {
    fn seal(&self, name: &str, secret: &str) -> Vec<u8> {
        self.seal(name, secret.as_bytes())
    }
    fn open(&self, name: &str, sealed: &[u8]) -> Result<String> {
        Ok(String::from_utf8(self.open(name, sealed)?)?)
    }
}

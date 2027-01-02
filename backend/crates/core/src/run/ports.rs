//! What this module asks others for.

use std::collections::BTreeMap;

use super::{Exercise, Job, Outcome, Outlook, Problem, Status};
use crate::kernel::{Actor, Result, async_trait};

/// Checks jobs on some machine.
#[async_trait]
pub trait Runner: Send + Sync {
    /// Returns a refusal only for a job that is wrong in itself. Any fault means that the
    /// runner is lost. If the future is dropped, the job ends, too.
    async fn check(&self, job: &Job) -> Result<Outcome>;
    /// Answers within a second, or not at all.
    async fn status(&self) -> Result<Status>;
}

/// Knows the exercises.
pub trait Catalogue: Send + Sync {
    fn exercise(&self, id: &str) -> Option<Exercise>;
}

/// Writes the program that checks cases of a problem in a language: the learner's source
/// and files beside it. [`super::harness::Writer`] is the one there is.
pub trait Harness: Send + Sync {
    fn compose(
        &self,
        language: &str,
        source: &str,
        problem: &Problem,
        cases: &[usize],
        marker: &str,
    ) -> Result<(String, BTreeMap<String, String>)>;
}

/// Is told of every run that ended with a verdict, and whether it solved the exercise.
/// `review_for` is set for a review run (spec 008).
#[async_trait]
pub trait Recorder: Send + Sync {
    async fn ran(
        &self,
        actor: &Actor,
        exercise: &str,
        solved: bool,
        review_for: &str,
    ) -> Result<()>;
}

/// Hears of a run: the outlook while it waits, the default one once it runs. An error ends
/// the run.
pub type Progress<'a> = &'a (dyn Fn(Outlook) -> Result<()> + Send + Sync);

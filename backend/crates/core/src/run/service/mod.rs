//! Checks solutions.

mod hall;

use std::future::poll_fn;
use std::pin::pin;
use std::sync::Arc;
use std::task::Poll;

use tokio::time::interval;

use super::line::unavailable;
use super::{
    Catalogue, Exercise, Harness, Job, MAX_SOURCE, Outcome, Progress, Recorder, Runner, SOLVED,
    Who, judged, parse_trace,
};
use crate::kernel::{Actor, Clock, Error, Kind, Result, Uuid, refusal};
use hall::{Hall, Place};

/// Checks solutions. Everybody waits in one line, which lives in memory.
pub struct Service {
    /// Makes the marker of a harness's lines; it must not be guessable from the source. Set
    /// by the wiring.
    pub nonce: Option<Arc<dyn Fn() -> String + Send + Sync>>,
    /// Writes the programs of problems; set by the wiring.
    pub harness: Option<Arc<dyn Harness>>,
    pub catalogue: Arc<dyn Catalogue>,
    pub recorder: Arc<dyn Recorder>,
    hall: Arc<Hall>,
}

/// What is to be run, and how.
struct Order<'a> {
    source: &'a str,
    /// Of a problem: every case, not only the examples.
    submit: bool,
    /// The level of a listing; empty for a run.
    assembly: &'a str,
}

impl Service {
    /// A service in front of the runners.
    pub fn new(
        catalogue: Arc<dyn Catalogue>,
        recorder: Arc<dyn Recorder>,
        runners: Vec<Arc<dyn Runner>>,
        now: Clock,
    ) -> Service {
        Service {
            nonce: None,
            harness: None,
            catalogue,
            recorder,
            hall: Arc::new(Hall::new(runners, now)),
        }
    }

    /// Runs a source text against an exercise and reports on the way where it stands.
    /// `address` is the caller's network address, for the limits of guests. `review_for` is
    /// set for a review run: the exercise the review is for. `submit`: for a problem, every
    /// case runs and may solve it; otherwise only the examples run, and nothing is noted.
    ///
    /// Dropping the future ends the run, also on its runner.
    #[allow(clippy::too_many_arguments)]
    pub async fn check(
        &self,
        actor: &Actor,
        address: &str,
        exercise: &str,
        source: &str,
        review_for: &str,
        submit: bool,
        progress: Progress<'_>,
    ) -> Result<Outcome> {
        let who = who(actor, actor.id, address);
        let order = Order {
            source,
            submit,
            assembly: "",
        };
        let res = self.queue(who, exercise, order, progress).await?;
        let e = self.catalogue.exercise(exercise);
        if !submit && e.is_some_and(|e| e.problem.is_some()) {
            return Ok(res);
        }
        // Also if the page is closed in the last moment.
        let recorder = self.recorder.clone();
        let (actor, solved) = (actor.clone(), res.verdict == SOLVED);
        let (exercise, review_for) = (exercise.to_owned(), review_for.to_owned());
        let noting = async move { recorder.ran(&actor, &exercise, solved, &review_for).await };
        tokio::spawn(noting).await??;
        Ok(res)
    }

    /// Whether the exercise passes with this source, without solving it. It stands in the
    /// line beside the actor's own run, not in its place.
    pub async fn passes(
        &self,
        actor: &Actor,
        address: &str,
        exercise: &str,
        source: &str,
    ) -> Result<bool> {
        let who = who(actor, beside(actor.id, 0xff), address);
        let order = Order {
            source,
            submit: true,
            assembly: "",
        };
        let res = self.queue(who, exercise, order, &|_| Ok(())).await?;
        Ok(res.verdict == SOLVED)
    }

    /// Compiles the source of a C or Rust exercise to assembly at level "0", "1" or "2",
    /// and runs nothing (spec 011, story 3). It waits in the line beside the actor's own
    /// run and is noted nowhere.
    pub async fn show_assembly(
        &self,
        actor: &Actor,
        address: &str,
        exercise: &str,
        source: &str,
        level: &str,
    ) -> Result<Outcome> {
        if !["0", "1", "2"].contains(&level) {
            let msg = format!("the level of optimization is 0, 1 or 2, not {level:?}");
            return Err(refusal(Kind::Invalid, msg));
        }
        let e = self.exercise(exercise)?;
        if e.problem.is_some() || !["c", "rust"].contains(&e.language.as_str()) {
            let msg = "the assembly can be shown for exercises in C and Rust only";
            return Err(refusal(Kind::Invalid, msg));
        }
        // A runner from before spec 011 would run the program instead.
        if !self.languages().await.iter().any(|l| l == "asm") {
            let msg = "showing the assembly is not available at the moment; try again later";
            return Err(refusal(Kind::Unavailable, msg));
        }
        let who = who(actor, beside(actor.id, 0x0f), address);
        let order = Order {
            source,
            submit: false,
            assembly: level,
        };
        self.queue(who, exercise, order, &|_| Ok(())).await
    }

    /// The languages some runner that is ready checks.
    pub async fn languages(&self) -> Vec<String> {
        self.hall.ask_runners().await;
        self.hall.languages()
    }

    /// The length of the line, for the log.
    pub fn waiting(&self) -> usize {
        self.hall.waiting()
    }

    fn exercise(&self, id: &str) -> Result<Exercise> {
        let none = || refusal(Kind::NotFound, format!("there is no exercise {id:?}"));
        self.catalogue.exercise(id).ok_or_else(none)
    }

    async fn queue(
        &self,
        who: Who,
        exercise: &str,
        order: Order<'_>,
        progress: Progress<'_>,
    ) -> Result<Outcome> {
        let e = self.exercise(exercise)?;
        check_source(order.source)?;
        self.hall.ask_runners().await;
        let place = self.hall.enter(who, &e.language)?;
        let work = async {
            let runner = wait(&place, progress).await?;
            self.run(&place, &*runner, e, order).await
        };
        let newer = "a newer run has replaced this one";
        unless(place.replaced(), work)
            .await
            .unwrap_or_else(|| Err(refusal(Kind::Conflict, newer)))
    }

    async fn run(
        &self,
        place: &Place,
        runner: &dyn Runner,
        e: Exercise,
        order: Order<'_>,
    ) -> Result<Outcome> {
        if e.problem.is_some() {
            return self.problem(place, runner, e, order).await;
        }
        let job = Job {
            exercise: e,
            source: order.source.to_owned(),
            assembly: order.assembly.to_owned(),
        };
        let mut res = self.send(place, runner, &job).await?;
        if !res.trace_text.is_empty() {
            let text = std::mem::take(&mut res.trace_text);
            res.trace = parse_trace(&text, order.source.matches('\n').count() + 1);
        }
        Ok(res)
    }

    /// Runs the learner's function in the harness of its language.
    async fn problem(
        &self,
        place: &Place,
        runner: &dyn Runner,
        mut e: Exercise,
        order: Order<'_>,
    ) -> Result<Outcome> {
        let p = e.problem.clone().unwrap_or_default();
        let wanted = |i: &usize| order.submit || p.cases[*i].example;
        let cases: Vec<usize> = (0..p.cases.len()).filter(wanted).collect();
        let nonce = self.nonce.as_ref().map_or_else(|| "0".to_owned(), |f| f());
        let marker = format!("KATALAB-{nonce}");
        let Some(harness) = &self.harness else {
            let msg = "problems cannot be checked here";
            return Err(refusal(Kind::Unavailable, msg));
        };
        let (source, files) = harness.compose(&e.language, order.source, &p, &cases, &marker)?;
        e.files = files;
        let job = Job {
            exercise: e,
            source,
            ..Job::default()
        };
        let res = self.send(place, runner, &job).await?;
        let language = &job.exercise.language;
        Ok(judged(&p, language, &cases, res, &marker, order.submit))
    }

    async fn send(&self, place: &Place, runner: &dyn Runner, job: &Job) -> Result<Outcome> {
        let start = (self.hall.now)();
        match runner.check(job).await {
            Ok(res) => {
                let took = (self.hall.now)() - start;
                self.hall.learn(&job.exercise.language, took);
                Ok(res)
            }
            Err(Error::Fault(_)) => {
                place.lose_runner();
                let msg = "the run was interrupted; please run it again";
                Err(refusal(Kind::Unavailable, msg))
            }
            refused => refused,
        }
    }
}

/// Who asks, under this id.
fn who(actor: &Actor, id: Uuid, address: &str) -> Who {
    Who {
        id,
        guest: actor.guest,
        address: address.to_owned(),
    }
}

/// An id of its own in the line for the same person.
fn beside(id: Uuid, mask: u8) -> Uuid {
    let mut bytes = id.into_bytes();
    bytes[0] ^= mask;
    Uuid::from_bytes(bytes)
}

fn check_source(source: &str) -> Result<()> {
    let wrong = |msg: String| Err(refusal(Kind::Invalid, msg));
    if source.trim().is_empty() {
        return wrong("the source text is empty".to_owned());
    }
    if source.len() > MAX_SOURCE {
        let most = MAX_SOURCE >> 10;
        return wrong(format!("the source text is larger than {most} KiB"));
    }
    if source.contains('\0') {
        return wrong("the source is not a text in UTF-8".to_owned());
    }
    Ok(())
}

/// Waits until it is this one's turn and returns its runner.
async fn wait(place: &Place, progress: Progress<'_>) -> Result<Arc<dyn Runner>> {
    /// The estimate changes with time alone, too.
    const AGAIN: std::time::Duration = std::time::Duration::from_secs(1);
    let mut again = interval(AGAIN);
    again.tick().await; // the first one is over at once
    let mut last = None;
    loop {
        let view = place.look();
        if !view.ready {
            return Err(unavailable());
        }
        if last != Some(view.outlook) {
            last = Some(view.outlook);
            progress(view.outlook)?;
        }
        if let Some(runner) = view.runner {
            return Ok(runner);
        }
        let later = async {
            again.tick().await;
        };
        unless(later, place.changed()).await;
    }
}

/// Does the work, unless this happens before it is done; then the work is dropped.
async fn unless<T>(this: impl Future<Output = ()>, work: impl Future<Output = T>) -> Option<T> {
    let (mut this, mut work) = (pin!(this), pin!(work));
    poll_fn(|cx| match this.as_mut().poll(cx) {
        Poll::Ready(()) => Poll::Ready(None),
        Poll::Pending => work.as_mut().poll(cx).map(Some),
    })
    .await
}

#[cfg(test)]
mod tests;

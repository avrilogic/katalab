//! The courses, and the work of somebody on one exercise.

use super::{DesignLesson, DesignTask};
use crate::kernel::{Kind, Result, Time, refusal};

/// The largest source text in bytes, the same as for a run.
pub const MAX_SOURCE: usize = 64 << 10;

/// A collection of exercises in one language.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Course {
    pub id: String,
    pub name: String,
    pub description: String,
    /// Empty for problems and system design.
    pub language: String,
    pub origin: String,
    pub license: String,
    pub credits: String,
    pub lessons: Vec<Lesson>,
    /// "exercises", "problems" for the algorithms course (spec 009) or "design" for system
    /// design (spec 010).
    pub kind: String,
}

/// A group of exercises with an introduction in Markdown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lesson {
    pub id: String,
    pub name: String,
    pub intro: String,
    pub exercises: Vec<Exercise>,
    /// The lessons before it on a roadmap (spec 009).
    pub requires: Vec<String>,
}

/// One source text to work on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Exercise {
    pub id: String,
    pub name: String,
    pub language: String,
    /// One sentence, and Markdown; either may be empty.
    pub description: String,
    pub hint: String,
    /// The one of its lesson.
    pub intro: String,
    pub source: String,
    pub solution: String,
    /// What it trains, the main one first.
    pub concepts: Vec<String>,
    /// Set for a problem: on a summary in a lesson, whose id has no language, and on each
    /// of its languages, which are the exercises that are opened, saved and solved
    /// (algorithms/<problem>/<language>).
    pub problem: Option<Problem>,
    /// This or the task is set in the system design course (spec 010).
    pub lesson: Option<DesignLesson>,
    pub task: Option<DesignTask>,
}

/// What a problem of the algorithms course adds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Problem {
    pub id: String,
    pub title: String,
    pub difficulty: String,
    pub classic: String,
    pub limits: String,
    pub languages: Vec<String>,
    pub examples: Vec<Example>,
    /// Of the idea, shown with the solution.
    pub explanation: String,
}

impl Problem {
    /// The exercise id of the problem in one language.
    pub fn variant(&self, course: &str, language: &str) -> String {
        format!("{course}/{}/{language}", self.id)
    }
}

/// A case shown on the page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Example {
    pub input: String,
    pub expected: String,
    pub explanation: String,
}

/// A group of concepts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Area {
    pub id: String,
    pub name: String,
    pub about: String,
}

/// An idea that exercises train.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Concept {
    pub id: String,
    pub name: String,
    pub area: String,
    pub explanation: String,
}

/// A page of the web app and the concepts it explains.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Explainer {
    pub id: String,
    pub concepts: Vec<String>,
}

/// How far a work is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Untouched,
    Started,
    Solved,
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            State::Untouched => "untouched",
            State::Started => "started",
            State::Solved => "solved",
        }
    }
}

/// What a store keeps of a work.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Data {
    pub exercise_id: String,
    pub source: String,
    /// Of the source: it grows with every change that is saved. 0 is the original, also if
    /// that was solved as it is.
    pub version: i64,
    /// None: never.
    pub changed_at: Option<Time>,
    /// The first time; none if it never was.
    pub solved_at: Option<Time>,
}

impl Data {
    /// The state, given the original source.
    pub fn state_for(&self, original: &str) -> State {
        if self.solved_at.is_some() {
            State::Solved
        } else if self.version == 0 || self.source == original {
            State::Untouched
        } else {
            State::Started
        }
    }
}

/// What one account has for one exercise. It is the aggregate of this module; a change goes
/// through its methods.
#[derive(Clone, Debug)]
pub struct Work {
    d: Data,
    original: String,
    written: bool,
}

impl Work {
    /// The work nobody has begun.
    pub fn new(e: &Exercise) -> Work {
        let d = Data {
            exercise_id: e.id.clone(),
            source: e.source.clone(),
            ..Data::default()
        };
        Work::restore(e, d)
    }

    /// For stores.
    pub fn restore(e: &Exercise, d: Data) -> Work {
        Work {
            d,
            original: e.source.clone(),
            written: false,
        }
    }

    /// For stores: the same work as it is after writing it.
    pub fn saved(&self) -> Work {
        let mut saved = self.clone();
        if self.written {
            saved.d.version += 1;
            saved.written = false;
        }
        saved
    }

    pub fn data(&self) -> &Data {
        &self.d
    }

    pub fn state(&self) -> State {
        self.d.state_for(&self.original)
    }

    /// Replaces the source, if `version` is the one the writer has read.
    pub fn write(&mut self, source: &str, version: i64, now: Time) -> Result<()> {
        if version != self.d.version {
            return Err(newer());
        }
        if source.len() > MAX_SOURCE {
            let msg = format!(
                "the source text is larger than {} KiB and is not saved",
                MAX_SOURCE >> 10
            );
            return Err(refusal(Kind::Invalid, msg));
        }
        if source.contains('\0') {
            let msg = "the source is not a text in UTF-8";
            return Err(refusal(Kind::Invalid, msg));
        }
        self.d.source = source.to_owned();
        self.d.changed_at = Some(now);
        self.written = true;
        Ok(())
    }

    /// Notes the first success and reports whether this was it. It leaves the source alone:
    /// saving is the page's work, and it may have a newer text.
    pub fn solve(&mut self, now: Time) -> bool {
        if self.d.solved_at.is_some() {
            return false;
        }
        if self.d.version == 0 {
            self.d.changed_at = Some(now);
        }
        self.d.solved_at = Some(now);
        true
    }

    /// The model solution to who has solved the exercise; for a problem, in the language of
    /// this work (FR-013).
    pub fn solution(&self, e: &Exercise) -> Result<String> {
        if self.state() != State::Solved {
            let msg = "the solution appears once you have solved the exercise";
            return Err(refusal(Kind::Precondition, msg));
        }
        Ok(e.solution.clone())
    }
}

/// The refusal of who writes on an old version, here and in a store.
pub fn newer() -> crate::kernel::Error {
    refusal(Kind::Conflict, "there is a newer version of your code")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::tests::{NOON, ex};
    use crate::kernel::Duration;

    #[test]
    fn a_work() {
        let e = ex("a/1");
        let mut w = Work::new(&e);
        assert_eq!((w.state(), &w.data().source), (State::Untouched, &e.source));
        let wrong = w.write("mine", 1, NOON).unwrap_err();
        assert!(wrong.is(Kind::Conflict));
        w.write("mine", 0, NOON).unwrap();
        assert_eq!(w.saved().state(), State::Started);
        let early = w.solution(&e).unwrap_err();
        assert!(early.is(Kind::Precondition));
        let mut w = w.saved();
        assert!(w.solve(NOON));
        assert_eq!(
            (w.state(), w.data().source.as_str()),
            (State::Solved, "mine")
        );
        assert!(!w.solve(NOON + Duration::HOUR));
        assert_eq!(w.data().solved_at, Some(NOON), "the first time counts");
        assert_eq!(w.solution(&e).unwrap(), "solution");
        // Starting over is writing the original; solved stays solved.
        w.write(&e.source, 1, NOON).unwrap();
        assert_eq!(w.state(), State::Solved);

        let d = Data {
            source: e.source.clone(),
            version: 3,
            ..Data::default()
        };
        let mut back = Work::restore(&e, d);
        assert_eq!(back.state(), State::Untouched, "back to the original");
        for bad in ["x".repeat(MAX_SOURCE + 1), "\0".to_owned()] {
            let refused = back.write(&bad, 3, NOON).unwrap_err();
            assert!(refused.is(Kind::Invalid));
        }
        back.write("", 3, NOON)
            .expect("an empty text may be saved, only not run");
    }

    #[test]
    fn solved_without_saving() {
        let mut w = Work::new(&ex("a/1"));
        assert!(w.solve(NOON));
        assert_eq!(w.saved().data().version, 0);
        assert_eq!(w.data().changed_at, Some(NOON));
    }
}

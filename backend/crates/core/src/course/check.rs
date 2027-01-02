//! Lessons and tasks of the system design course (spec 010).

use std::collections::HashMap;

use serde::Deserialize;
use serde::de::IgnoredAny;

use super::{State, Work};
use crate::kernel::{Kind, Result, Time, refusal};

/// How a check is answered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckKind {
    /// One of a few options.
    #[default]
    Choice,
    /// The items brought into their order.
    Order,
    /// A number within a factor of the answer.
    Estimate,
}

impl CheckKind {
    pub fn as_str(self) -> &'static str {
        match self {
            CheckKind::Choice => "choice",
            CheckKind::Order => "order",
            CheckKind::Estimate => "estimate",
        }
    }

    pub fn parse(s: &str) -> Option<CheckKind> {
        [CheckKind::Choice, CheckKind::Order, CheckKind::Estimate]
            .into_iter()
            .find(|k| k.as_str() == s)
    }
}

/// One of a choice, with why it is right or wrong.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub text: String,
    pub why: String,
}

/// A short question after a lesson, checked by rules.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Check {
    pub id: String,
    pub kind: CheckKind,
    pub question: String,
    /// For a choice, with the index of the right one.
    pub options: Vec<Choice>,
    pub correct: usize,
    /// For an order, in their right one.
    pub items: Vec<String>,
    /// For an estimate: right is `value / factor` to `value * factor`. `worked` is the
    /// calculation, in Markdown.
    pub value: f64,
    pub factor: f64,
    pub unit: String,
    pub worked: String,
    /// Explains the answer of an order or an estimate.
    pub why: String,
}

/// To a check: the index of an option, the indexes of the items in the learner's order, or a
/// number.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answer {
    pub choice: usize,
    pub order: Vec<usize>,
    pub number: f64,
}

impl Check {
    /// Whether `a` is the answer.
    pub fn right(&self, a: &Answer) -> bool {
        match self.kind {
            CheckKind::Choice => a.choice == self.correct,
            CheckKind::Order => a.order.iter().copied().eq(0..self.items.len()),
            CheckKind::Estimate => {
                let n = a.number;
                n.is_finite()
                    && n > 0.0
                    && n >= self.value / self.factor
                    && n <= self.value * self.factor
            }
        }
    }
}

/// A lesson: a model in the web app, the rule to remember and checks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DesignLesson {
    pub question: String,
    pub summary: String,
    pub rule: String,
    pub checks: Vec<Check>,
}

/// Gives a product and its requirements; the learner works through fixed steps and draws a
/// diagram (stories 3 and 4).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DesignTask {
    /// Markdown.
    pub product: String,
    pub functional: Vec<String>,
    pub non_functional: Vec<String>,
    pub steps: Vec<DesignStep>,
    pub max_boxes: usize,
    pub max_arrows: usize,
    pub rubric: Vec<RubricPoint>,
    /// One possible design, in the form of a work's text. It goes to the page only after a
    /// submission or once the task is done (FR-008).
    pub example: String,
}

/// Of a task; the prompt says what this task wants in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DesignStep {
    pub id: String,
    pub title: String,
    pub prompt: String,
}

/// The ids and titles of the steps of every design task, in their order.
pub const STEPS: [(&str, &str); 7] = [
    ("requirements", "Requirements"),
    ("estimates", "Estimates"),
    ("api", "Interface"),
    ("data", "Data model"),
    ("diagram", "High-level design"),
    ("deep", "Deep dive"),
    ("tradeoffs", "Trade-offs"),
];

/// What a review looks for: a must-have or a good idea, and the lesson that explains it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RubricPoint {
    pub id: String,
    pub text: String,
    pub must: bool,
    pub lesson: String,
}

/// The original text of every task: nothing written, nothing drawn.
pub const EMPTY_DESIGN: &str = r#"{"v":1,"steps":{},"diagram":{"boxes":[],"arrows":[]}}"#;

impl Work {
    /// Solves a lesson whose checks are all answered right and reports whether this was the
    /// first time.
    pub fn complete(
        &mut self,
        l: &DesignLesson,
        answers: &HashMap<String, Answer>,
        now: Time,
    ) -> Result<bool> {
        for (i, c) in l.checks.iter().enumerate() {
            if !answers.get(&c.id).is_some_and(|a| c.right(a)) {
                let msg = format!("the answer to question {} is not right yet", i + 1);
                return Err(refusal(Kind::Invalid, msg));
            }
        }
        Ok(self.solve(now))
    }

    /// Completes a task by the learner's own word, after they have compared their design with
    /// the rubric and the example. Only when the tutor cannot review it (story 4.5); one that
    /// is done stays done.
    pub fn tick(&mut self, can_review: bool, now: Time) -> Result<bool> {
        if can_review && self.state() != State::Solved {
            let msg = "the tutor can review this design; submit it for a review";
            return Err(refusal(Kind::Precondition, msg));
        }
        Ok(self.solve(now))
    }

    /// The example design to who has done the task or submits a design that is not empty
    /// (FR-008).
    pub fn example(&self, t: &DesignTask, submitted: &str) -> Result<String> {
        if self.state() != State::Solved && !drawn_or_written(submitted) {
            let msg = "the example appears once you have submitted a design of your own";
            return Err(refusal(Kind::Precondition, msg));
        }
        Ok(t.example.clone())
    }
}

/// Whether a design has a box or a step with text.
fn drawn_or_written(source: &str) -> bool {
    /// A null counts like a field that is missing.
    #[derive(Default, Deserialize)]
    #[serde(default)]
    struct Design {
        steps: Option<HashMap<String, Option<String>>>,
        diagram: Option<Diagram>,
    }
    #[derive(Default, Deserialize)]
    #[serde(default)]
    struct Diagram {
        boxes: Option<Vec<IgnoredAny>>,
    }

    let Ok(d) = serde_json::from_str::<Design>(source) else {
        return false;
    };
    let boxes = d.diagram.and_then(|d| d.boxes).unwrap_or_default();
    let steps = d.steps.unwrap_or_default();
    let mut texts = steps.values().flatten();
    !boxes.is_empty() || texts.any(|s| !s.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Exercise;
    use crate::course::tests::NOON;
    use crate::kernel::Duration;

    fn number(number: f64) -> Answer {
        Answer {
            number,
            ..Answer::default()
        }
    }

    fn option(choice: usize) -> Answer {
        Answer {
            choice,
            ..Answer::default()
        }
    }

    fn order(order: &[usize]) -> Answer {
        Answer {
            order: order.to_vec(),
            ..Answer::default()
        }
    }

    fn choice(id: &str, correct: usize) -> Check {
        Check {
            id: id.into(),
            options: vec![Choice::default(), Choice::default()],
            correct,
            ..Check::default()
        }
    }

    fn estimate(id: &str, value: f64, factor: f64) -> Check {
        Check {
            id: id.into(),
            kind: CheckKind::Estimate,
            value,
            factor,
            ..Check::default()
        }
    }

    #[test]
    fn what_is_right() {
        let (pick, guess) = (choice("", 1), estimate("", 1000.0, 3.0));
        let sort = Check {
            kind: CheckKind::Order,
            items: ["x", "y", "z"].map(String::from).to_vec(),
            ..Check::default()
        };
        for (name, check, a, right) in [
            ("choice right", &pick, option(1), true),
            ("choice wrong", &pick, option(0), false),
            ("choice out of range", &pick, option(7), false),
            ("order right", &sort, order(&[0, 1, 2]), true),
            ("order swapped", &sort, order(&[1, 0, 2]), false),
            ("order short", &sort, order(&[0, 1]), false),
            ("order long", &sort, order(&[0, 1, 2, 3]), false),
            ("order with a repeat", &sort, order(&[0, 1, 1]), false),
            ("estimate exact", &guess, number(1000.0), true),
            (
                "estimate at the low edge",
                &guess,
                number(1000.0 / 3.0),
                true,
            ),
            ("estimate at the high edge", &guess, number(3000.0), true),
            ("estimate too low", &guess, number(333.0), false),
            ("estimate too high", &guess, number(3001.0), false),
            ("estimate zero", &guess, number(0.0), false),
            ("estimate negative", &guess, number(-1000.0), false),
            ("estimate not a number", &guess, number(f64::NAN), false),
            ("estimate infinite", &guess, number(f64::INFINITY), false),
        ] {
            assert_eq!(check.right(&a), right, "{name}");
        }
        assert_eq!(CheckKind::parse("riddle"), None);
        assert_eq!(CheckKind::parse("order"), Some(CheckKind::Order));
    }

    #[test]
    fn a_lesson_is_completed() {
        let l = DesignLesson {
            checks: vec![choice("a", 0), estimate("b", 10.0, 2.0)],
            ..DesignLesson::default()
        };
        let mut w = Work::new(&Exercise {
            id: "system-design/x".into(),
            lesson: Some(l.clone()),
            ..Exercise::default()
        });
        let with = |b: Option<f64>| {
            let b = b.map(|n| ("b".to_owned(), number(n)));
            let a = [("a".to_owned(), option(0))];
            HashMap::from_iter(a.into_iter().chain(b))
        };
        for wrong in [None, Some(30.0)] {
            let no = w.complete(&l, &with(wrong), NOON).unwrap_err();
            assert!(no.is(Kind::Invalid) && w.state() != State::Solved);
            assert_eq!(no.to_string(), "the answer to question 2 is not right yet");
        }
        let right = with(Some(12.0));
        assert!(w.complete(&l, &right, NOON).unwrap());
        assert_eq!(w.state(), State::Solved);
        assert!(!w.complete(&l, &right, NOON + Duration::HOUR).unwrap());
        assert_eq!(w.data().solved_at, Some(NOON));
    }

    #[test]
    fn a_tick_and_the_example() {
        let task = DesignTask {
            example: r#"{"v":1}"#.into(),
            ..DesignTask::default()
        };
        let mut w = Work::new(&Exercise {
            id: "system-design/t".into(),
            source: EMPTY_DESIGN.into(),
            task: Some(task.clone()),
            ..Exercise::default()
        });
        let no = w.tick(true, NOON).unwrap_err();
        assert!(no.is(Kind::Precondition) && w.state() != State::Solved);
        for empty in [
            "",
            EMPTY_DESIGN,
            "not json",
            r#"{"steps":{"api":"  "},"diagram":{"boxes":[]}}"#,
            r#"{"steps":null,"diagram":{"boxes":null}}"#,
            r#"{"steps":{"api":1},"diagram":{"boxes":[{}]}}"#,
        ] {
            let no = w.example(&task, empty).unwrap_err();
            assert!(no.is(Kind::Precondition), "{empty}");
        }
        for mine in [
            r#"{"steps":{"api":"POST /links"}}"#,
            r#"{"diagram":{"boxes":[{"id":"a"}]}}"#,
        ] {
            assert_eq!(w.example(&task, mine).unwrap(), task.example, "{mine}");
        }
        assert!(w.tick(false, NOON).unwrap());
        assert_eq!(w.state(), State::Solved);
        assert!(!w.tick(true, NOON).unwrap(), "done before");
        assert_eq!(w.example(&task, "").unwrap(), task.example, "once done");
    }
}

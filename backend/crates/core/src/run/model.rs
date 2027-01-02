//! What is checked, and what comes back.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::{CaseResult, Json, Trace};
use crate::kernel::Duration;

/// The largest source text in bytes; the runner has the same.
pub const MAX_SOURCE: usize = 64 << 10;

/// The runner's word for success, the only one this core needs.
pub const SOLVED: &str = "solved";

/// Says how a solution is checked.
#[derive(Clone, Debug, Default)]
pub struct Exercise {
    pub id: String,
    pub language: String,
    pub has_tests: bool,
    pub strict_lints: bool,
    /// Files the program reads.
    pub files: BTreeMap<String, String>,
    /// Warnings that do not count.
    pub relax: Vec<String>,
    /// Set for a problem of the algorithms course (spec 009).
    pub problem: Option<Arc<Problem>>,
}

/// What a runner gets.
#[derive(Clone, Debug, Default)]
pub struct Job {
    pub exercise: Exercise,
    pub source: String,
    /// If set, asks for the compiler's listing at this level instead of a run (spec 011,
    /// story 3).
    pub assembly: String,
}

/// What a runner answers, Go's `Result`. The verdict and the kind of a step are its words;
/// rpc translates them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub verdict: String,
    pub limit: String,
    pub steps: Vec<Step>,
    /// For a problem: each case that ran, and how many passed of how many.
    pub cases: Vec<CaseResult>,
    pub passed: usize,
    pub total: usize,
    /// The index of the first case that failed; -1 if the program ended well before any
    /// case failed and not all came back.
    pub failed: i32,
    /// What the problem expects, for "too slow".
    pub complexity: String,
    /// The listing of a job with `assembly` set; `cut` says it was longer than the runner's
    /// budget.
    pub assembly: String,
    pub cut: bool,
    /// What the runner sent for the stepper; `trace` is that, checked (spec 011, story 2).
    pub trace_text: String,
    pub trace: Option<Trace>,
}

/// One command the runner ran.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Step {
    pub kind: String,
    pub output: String,
    pub truncated: bool,
    pub duration: Duration,
}

/// A runner's word about itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    pub ready: bool,
    pub capacity: usize,
    /// Languages it checks; empty for a runner from before Go and Python.
    pub languages: Vec<String>,
}

/// How a problem of the algorithms course is checked (spec 009): one function, called by a
/// harness for every case.
#[derive(Clone, Debug, Default)]
pub struct Problem {
    /// In snake_case; Go gets it in camelCase.
    pub function: String,
    pub params: Vec<Param>,
    pub result: Param,
    /// A list result may come in any order.
    pub any_order: bool,
    pub cases: Vec<Case>,
    /// The time a large case may take, per language, measured from the reference (FR-010).
    pub limits_ms: BTreeMap<String, i64>,
    /// What the problem expects.
    pub complexity: String,
}

/// An argument or the result.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Param {
    pub name: String,
    pub kind: Type,
}

/// The types the harnesses know.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Type {
    #[default]
    Int,
    Bool,
    Text,
    Ints,
    Texts,
    /// int[][]
    Grid,
    List,
    Tree,
}

impl Type {
    /// A type by its name in a problem's file.
    pub fn parse(name: &str) -> Option<Type> {
        Some(match name {
            "int" => Type::Int,
            "bool" => Type::Bool,
            "string" => Type::Text,
            "int[]" => Type::Ints,
            "string[]" => Type::Texts,
            "int[][]" => Type::Grid,
            "list" => Type::List,
            "tree" => Type::Tree,
            _ => return None,
        })
    }

    /// Of these, null is an empty one.
    pub(super) fn is_list(self) -> bool {
        matches!(self, Type::Ints | Type::Texts | Type::Grid | Type::List)
    }
}

/// One test. A large case has `generate` instead of `args`.
#[derive(Clone, Debug, Default)]
pub struct Case {
    pub args: Vec<Json>,
    pub expected: Json,
    pub example: bool,
    pub showable: bool,
    /// Makes the arguments in the program from a fixed seed, so that megabytes of input
    /// never travel (FR-003); one per parameter.
    pub generate: Vec<Gen>,
    /// Names how large it is, for "too slow": "n = 100,000".
    pub size: String,
}

/// One argument of a large case: a plain value, or ints or a text made by splitmix64 from a
/// seed.
#[derive(Clone, Debug, PartialEq)]
pub enum Gen {
    Value(Json),
    Ints {
        count: i64,
        min: i64,
        max: i64,
        seed: u64,
    },
    Text {
        length: i64,
        alphabet: String,
        seed: u64,
    },
}

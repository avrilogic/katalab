//! The problems of the algorithms course (spec 009). Every text, example and test is
//! written for KataLab.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use include_dir::{Dir, include_dir};
use serde::{Deserialize, Deserializer};

use crate::{RawValue, json, must, text};

static FILES: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../problems");

/// Languages a problem is offered in, with the suffix of their files.
pub const LANGUAGES: [(&str, &str); 5] = [
    ("rust", ".rs"),
    ("c", ".c"),
    ("go", ".go"),
    ("python", ".py"),
    ("cpp", ".cpp"),
];

/// Types the harnesses know.
pub const TYPES: [&str; 8] = [
    "int", "bool", "string", "int[]", "string[]", "int[][]", "list", "tree",
];

/// course.json: the course and its patterns in order.
#[derive(Clone, Debug, Deserialize)]
pub struct Course {
    pub id: String,
    pub name: String,
    pub description: String,
    pub patterns: Vec<Pattern>,
}

/// A group of problems that share an idea.
#[derive(Clone, Debug, Deserialize)]
pub struct Pattern {
    pub id: String,
    pub name: String,
    /// The patterns that come before it on the roadmap.
    #[serde(default)]
    pub requires: Vec<String>,
    pub problems: Vec<String>,
    /// Markdown, from <pattern>.md.
    #[serde(skip)]
    pub intro: String,
}

/// One argument of the function, or its result.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Param {
    pub name: String,
    /// One of [`TYPES`].
    #[serde(rename = "type")]
    pub kind: String,
}

/// One test: the arguments in the order of the signature, and the expected result, as
/// JSON.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Case {
    pub args: Vec<Box<RawValue>>,
    #[serde(deserialize_with = "raw")]
    pub expected: Option<Box<RawValue>>,
    /// Shown on the page and run by "Run".
    pub example: bool,
    /// Its input may be shown after it failed.
    pub showable: bool,
    /// Of an example; empty otherwise.
    pub explanation: String,
    /// Makes a large case in the program instead of `args`, one per parameter; `size` says
    /// how large it is ("n = 100,000").
    pub generate: Vec<Gen>,
    pub size: String,
}

/// An argument of a large case: a plain value, or ints or a text made by splitmix64 from a
/// seed.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Gen {
    #[serde(deserialize_with = "raw")]
    pub value: Option<Box<RawValue>>,
    pub ints: i64,
    pub text: i64,
    pub min: i64,
    pub max: i64,
    pub alphabet: String,
    pub seed: u64,
}

/// A null that is written down is a value, too.
fn raw<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Box<RawValue>>, D::Error> {
    Box::<RawValue>::deserialize(d).map(Some)
}

/// problem.json with what it names.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Problem {
    #[serde(skip)]
    pub id: String,
    pub title: String,
    pub difficulty: String,
    #[serde(skip)]
    pub pattern: String,
    /// The name of the well-known pattern it trains.
    pub classic: String,
    pub concepts: Vec<String>,
    /// Its name in snake_case; Go uses camelCase.
    pub function: String,
    pub params: Vec<Param>,
    pub result: Param,
    /// A list result may come in any order.
    pub any_order: bool,
    /// What the problem expects; `limits_ms` is the time a large case may take per
    /// language, measured from the reference (FR-010).
    pub complexity: String,
    pub limits_ms: BTreeMap<String, i64>,
    /// A solution that is right but too slow, per language; empty for a problem without
    /// large cases.
    #[serde(skip)]
    pub naive: BTreeMap<String, String>,
    /// This, the limits and the explanation are Markdown.
    #[serde(skip)]
    pub statement: String,
    pub limits: String,
    #[serde(skip)]
    pub explanation: String,
    #[serde(skip)]
    pub cases: Vec<Case>,
    /// The languages it has, in the order of [`LANGUAGES`].
    #[serde(skip)]
    pub langs: Vec<String>,
    /// By language.
    #[serde(skip)]
    pub starter: BTreeMap<String, String>,
    #[serde(skip)]
    pub solution: BTreeMap<String, String>,
}

/// Heads the Go files of a problem, so that the go command does not take them for a
/// package; learners never see it.
const GO_IGNORE: &str = "//go:build ignore\n\n";

/// The course and its problems by id.
pub fn load() -> &'static (Course, BTreeMap<String, Problem>) {
    static ALL: LazyLock<(Course, BTreeMap<String, Problem>)> = LazyLock::new(read);
    &ALL
}

fn read() -> (Course, BTreeMap<String, Problem>) {
    let mut c: Course = json(&FILES, "course.json");
    let mut all = BTreeMap::new();
    for pt in &mut c.patterns {
        pt.intro = must(&FILES, &format!("patterns/{}.md", pt.id)).to_owned();
        for id in &pt.problems {
            all.insert(id.clone(), problem(id, &pt.id));
        }
    }
    (c, all)
}

fn problem(id: &str, pattern: &str) -> Problem {
    let mut p: Problem = json(&FILES, &format!("{id}/problem.json"));
    p.cases = json(&FILES, &format!("{id}/tests.json"));
    p.id = id.to_owned();
    p.pattern = pattern.to_owned();
    p.statement = must(&FILES, &format!("{id}/statement.md")).to_owned();
    p.explanation = must(&FILES, &format!("{id}/explanation.md")).to_owned();
    let source = |kind: &str, suffix: &str| {
        let text = text(&FILES, &format!("{id}/{kind}{suffix}"))?;
        Some(text.strip_prefix(GO_IGNORE).unwrap_or(text).to_owned())
    };
    for (lang, suffix) in LANGUAGES {
        let Some(starter) = source("starter", suffix) else {
            continue;
        };
        p.langs.push(lang.to_owned());
        if let Some(naive) = source("naive", suffix) {
            p.naive.insert(lang.to_owned(), naive);
        }
        p.starter.insert(lang.to_owned(), starter);
        let solution = source("solution", suffix);
        let solution = solution.unwrap_or_else(|| panic!("{id} has no solution{suffix}"));
        p.solution.insert(lang.to_owned(), solution);
    }
    p
}

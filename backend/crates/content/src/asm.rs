//! The assembly course (spec 011): x86-64 in Intel syntax, lessons of exercises, each
//! with its task, hint, starter, model solution and, for a function, the C harness that
//! calls it. Every text and test is written for KataLab.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use include_dir::{Dir, include_dir};
use serde::Deserialize;

use crate::{json, must, text};

static FILES: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../asm");

/// course.json: the course and its lessons in order.
#[derive(Clone, Debug, Deserialize)]
pub struct Course {
    pub id: String,
    pub name: String,
    pub description: String,
    pub lessons: Vec<Lesson>,
}

/// A group of exercises, with an introduction in lessons/<id>.md.
#[derive(Clone, Debug, Deserialize)]
pub struct Lesson {
    pub id: String,
    pub name: String,
    pub exercises: Vec<String>,
    #[serde(skip)]
    pub intro: String,
}

/// exercises/<id>/: exercise.json and the files beside it.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Exercise {
    #[serde(skip)]
    pub id: String,
    pub title: String,
    pub description: String,
    /// The main one first (spec 008).
    pub concepts: Vec<String>,
    /// What a program must end with and print; none and empty when the harness decides.
    pub exit: Option<i64>,
    pub output: String,
    /// This and the hint are Markdown.
    #[serde(skip)]
    pub task: String,
    #[serde(skip)]
    pub hint: String,
    #[serde(skip)]
    pub starter: String,
    #[serde(skip)]
    pub solution: String,
    /// The C program that calls a function; empty for a program of its own.
    #[serde(skip)]
    pub harness: String,
}

impl Exercise {
    /// What the runner gets beside the source: the harness and what asmrun compares.
    pub fn files(&self) -> BTreeMap<String, String> {
        let mut f = BTreeMap::new();
        if !self.harness.is_empty() {
            f.insert("harness.c".to_owned(), self.harness.clone());
        }
        if let Some(exit) = self.exit {
            f.insert("expected_exit.txt".to_owned(), exit.to_string());
        }
        if !self.output.is_empty() {
            f.insert("expected_output.txt".to_owned(), self.output.clone());
        }
        f
    }
}

/// The course and its exercises by id.
pub fn load() -> &'static (Course, BTreeMap<String, Exercise>) {
    static ALL: LazyLock<(Course, BTreeMap<String, Exercise>)> = LazyLock::new(read);
    &ALL
}

fn read() -> (Course, BTreeMap<String, Exercise>) {
    let mut c: Course = json(&FILES, "course.json");
    let mut all = BTreeMap::new();
    for l in &mut c.lessons {
        l.intro = must(&FILES, &format!("lessons/{}.md", l.id)).to_owned();
        for id in &l.exercises {
            let read = |name: &str| must(&FILES, &format!("exercises/{id}/{name}")).to_owned();
            let mut e: Exercise = json(&FILES, &format!("exercises/{id}/exercise.json"));
            e.id = id.clone();
            e.task = read("task.md");
            e.hint = read("hint.md");
            e.starter = read("starter.s");
            e.solution = read("solution.s");
            let harness = text(&FILES, &format!("exercises/{id}/harness.c"));
            e.harness = harness.unwrap_or_default().to_owned();
            all.insert(id.clone(), e);
        }
    }
    (c, all)
}

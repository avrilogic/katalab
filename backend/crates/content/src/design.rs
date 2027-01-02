//! The system design course (spec 010): its parts, lessons with their checks, and design
//! tasks. Every text, number and task is written for KataLab.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use include_dir::{Dir, include_dir};
use serde::Deserialize;

use crate::{RawValue, json, text};

static FILES: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../design");

/// course.json: the course and its parts in order.
#[derive(Clone, Debug, Deserialize)]
pub struct Course {
    pub id: String,
    pub name: String,
    pub description: String,
    pub parts: Vec<Part>,
}

/// A group of entries; an entry is the id of a lesson or a task.
#[derive(Clone, Debug, Deserialize)]
pub struct Part {
    pub id: String,
    pub name: String,
    pub intro: String,
    pub entries: Vec<String>,
}

/// One of a choice.
#[derive(Clone, Debug, Deserialize)]
pub struct Choice {
    pub text: String,
    pub why: String,
}

/// What is asked after a lesson.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Check {
    pub id: String,
    pub kind: String,
    pub question: String,
    pub options: Vec<Choice>,
    pub correct: usize,
    pub items: Vec<String>,
    pub value: f64,
    pub factor: f64,
    pub unit: String,
    pub worked: String,
    pub why: String,
}

/// lessons/<id>.json, and its further text from lessons/<id>.md.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Lesson {
    #[serde(skip)]
    pub id: String,
    pub title: String,
    pub question: String,
    pub summary: String,
    pub rule: String,
    pub concepts: Vec<String>,
    pub checks: Vec<Check>,
    /// Markdown below the model; may be empty.
    #[serde(skip)]
    pub more: String,
}

/// How much a design may have.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Limits {
    pub boxes: usize,
    pub arrows: usize,
}

/// tasks/<id>.json: a design task with its rubric and one possible design.
#[derive(Clone, Debug, Deserialize)]
pub struct Task {
    #[serde(skip)]
    pub id: String,
    pub title: String,
    pub summary: String,
    pub product: String,
    pub functional: Vec<String>,
    #[serde(rename = "nonfunctional")]
    pub non_functional: Vec<String>,
    /// Say per step what this task wants in it.
    pub prompts: BTreeMap<String, String>,
    pub limits: Limits,
    pub concepts: Vec<String>,
    pub rubric: Vec<Point>,
    /// One possible design, in the form of a work's text, as it is written in the file.
    pub example: Box<RawValue>,
}

/// One of a rubric; the lesson is the id of one of this course.
#[derive(Clone, Debug, Deserialize)]
pub struct Point {
    pub id: String,
    pub text: String,
    pub must: bool,
    pub lesson: String,
}

/// The whole course.
pub struct All {
    pub course: Course,
    /// By id.
    pub lessons: BTreeMap<String, Lesson>,
    pub tasks: BTreeMap<String, Task>,
}

/// The course with its lessons and tasks.
pub fn load() -> &'static All {
    static ALL: LazyLock<All> = LazyLock::new(read);
    &ALL
}

fn read() -> All {
    let course: Course = json(&FILES, "course.json");
    let (mut lessons, mut tasks) = (BTreeMap::new(), BTreeMap::new());
    for id in course.parts.iter().flat_map(|p| &p.entries) {
        let (task, lesson) = (format!("tasks/{id}.json"), format!("lessons/{id}.json"));
        if text(&FILES, &task).is_some() {
            let mut t: Task = json(&FILES, &task);
            t.id = id.clone();
            tasks.insert(id.clone(), t);
        } else if text(&FILES, &lesson).is_some() {
            let mut l: Lesson = json(&FILES, &lesson);
            l.id = id.clone();
            let more = text(&FILES, &format!("lessons/{id}.md"));
            l.more = more.unwrap_or_default().to_owned();
            lessons.insert(id.clone(), l);
        }
    }
    All {
        course,
        lessons,
        tasks,
    }
}

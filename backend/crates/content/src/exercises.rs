//! The courses' files; `backend/exercises/README.md` says where they come from.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use include_dir::{Dir, include_dir};
use serde::Deserialize;

use crate::{json, must, text};

static FILES: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../exercises");

/// A course.json. What it only names there (sources, solutions, introductions) is read
/// too.
#[derive(Clone, Debug, Deserialize)]
pub struct Course {
    pub id: String,
    pub name: String,
    pub description: String,
    pub language: String,
    /// The address of the collection.
    pub origin: String,
    pub license: String,
    pub credits: String,
    pub lessons: Vec<Lesson>,
}

/// A group of exercises.
#[derive(Clone, Debug, Deserialize)]
pub struct Lesson {
    pub id: String,
    pub name: String,
    /// Markdown.
    #[serde(skip)]
    pub intro: String,
    pub exercises: Vec<Exercise>,
}

/// One file to work on.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Exercise {
    /// Unique among all courses, "rustlings/if1"; the file has only the part after the
    /// course.
    pub id: String,
    pub name: String,
    /// Of its course.
    #[serde(skip)]
    pub language: String,
    /// One sentence, and Markdown; either may be empty.
    pub description: String,
    pub hint: String,
    #[serde(skip)]
    pub source: String,
    #[serde(skip)]
    pub solution: String,
    pub has_tests: bool,
    pub strict_lints: bool,
    /// The original already works.
    pub solved_as_is: bool,
    /// Names warnings that do not count.
    pub relax: Vec<String>,
    /// Read by the program, by name.
    #[serde(skip)]
    pub files: BTreeMap<String, String>,
    /// What the course.json says about them.
    #[serde(rename = "files")]
    pub file_names: Vec<String>,
    /// What it trains, the main one first; from tags/<course>.json.
    #[serde(skip)]
    pub concepts: Vec<String>,
}

/// A group of concepts.
#[derive(Clone, Debug, Deserialize)]
pub struct Area {
    pub id: String,
    pub name: String,
    pub about: String,
}

/// An idea that exercises train. Its id never changes.
#[derive(Clone, Debug, Deserialize)]
pub struct Concept {
    pub id: String,
    pub name: String,
    pub area: String,
    pub explanation: String,
}

/// The areas and concepts of concepts.json, in their order.
#[derive(Clone, Debug, Deserialize)]
pub struct Concepts {
    pub areas: Vec<Area>,
    pub concepts: Vec<Concept>,
}

/// A page of the web app (webui/src/lib/explain/explainers.ts) with the concepts it
/// explains, the main one first.
#[derive(Clone, Debug, Deserialize)]
pub struct Explainer {
    pub id: String,
    pub concepts: Vec<String>,
}

/// concepts.json.
pub fn concepts() -> &'static Concepts {
    static ALL: LazyLock<Concepts> = LazyLock::new(|| json(&FILES, "concepts.json"));
    &ALL
}

/// explainers.json.
pub fn explainers() -> &'static [Explainer] {
    static ALL: LazyLock<Vec<Explainer>> = LazyLock::new(|| json(&FILES, "explainers.json"));
    &ALL
}

/// An exercise's id within its course to its concepts. A course without the file has no
/// tags.
pub fn tags(course: &str) -> BTreeMap<String, Vec<String>> {
    let path = format!("tags/{course}.json");
    match text(&FILES, &path) {
        Some(_) => json(&FILES, &path),
        None => BTreeMap::new(),
    }
}

/// Every course, in the order of the folders' names backwards, so that Rustlings comes
/// first.
pub fn load() -> &'static [Course] {
    static ALL: LazyLock<Vec<Course>> = LazyLock::new(|| {
        let names = FILES.dirs().map(|d| d.path().to_str().expect("a name"));
        let is_course = |dir: &&str| text(&FILES, &format!("{dir}/course.json")).is_some();
        let mut dirs: Vec<&str> = names.filter(is_course).collect();
        dirs.sort_unstable();
        dirs.into_iter().rev().map(course).collect()
    });
    &ALL
}

fn course(dir: &str) -> Course {
    let mut c: Course = json(&FILES, &format!("{dir}/course.json"));
    let ext = match c.language.as_str() {
        "rust" => ".rs",
        "c" => ".c",
        "go" => ".go",
        "python" => ".py",
        other => panic!("{dir}: unknown language {other:?}"),
    };
    let tagged = tags(&c.id);
    for l in &mut c.lessons {
        let at = format!("{dir}/{}", l.id);
        let read = |name: &str| must(&FILES, &format!("{at}/{name}")).to_owned();
        l.intro = read("README.md");
        for e in &mut l.exercises {
            e.concepts = tagged.get(&e.id).cloned().unwrap_or_default();
            e.id = format!("{}/{}", c.id, e.id);
            e.language = c.language.clone();
            e.source = read(&format!("{}{ext}", e.name));
            e.solution = read(&format!("{}.solution{ext}", e.name));
            e.files = e.file_names.iter().map(|f| (f.clone(), read(f))).collect();
        }
    }
    c
}

/// The exercises of every course in order.
pub fn all() -> impl Iterator<Item = &'static Exercise> {
    let lessons = load().iter().flat_map(|c| &c.lessons);
    lessons.flat_map(|l| &l.exercises)
}

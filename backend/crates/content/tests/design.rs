//! The system design course: its lessons can be answered, and its tasks can be done.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use katalab_content::design::load;
use katalab_content::exercises::concepts;
use serde::Deserialize;

/// The concepts of system design.
fn known() -> HashSet<&'static str> {
    let of_design = concepts().concepts.iter().filter(|k| k.area == "design");
    of_design.map(|k| k.id.as_str()).collect()
}

fn full(texts: &[&str]) -> bool {
    texts.iter().all(|t| !t.is_empty())
}

/// FR-001 to FR-003: every entry is complete, names known concepts of the area, and every check
/// can be answered.
#[test]
fn every_lesson_is_complete() {
    let c = load();
    let known = known();
    let mut seen = HashSet::new();
    let mut count = 0;
    for p in &c.course.parts {
        let complete = full(&[&p.id, &p.name, &p.intro]) && !p.entries.is_empty();
        assert!(complete, "part {:?} is not complete", p.id);
        for id in &p.entries {
            assert!(seen.insert(id.as_str()), "{id} is in the course twice");
            if c.tasks.contains_key(id) {
                continue;
            }
            let l = c.lessons.get(id);
            let l = l.unwrap_or_else(|| panic!("{id} has no lesson"));
            count += 1;
            assert!(
                full(&[&l.title, &l.question, &l.summary, &l.rule]),
                "{id}: title, question, summary or rule missing"
            );
            let n = l.concepts.len();
            assert!((1..=3).contains(&n), "{id} has {n} concepts");
            for k in &l.concepts {
                let fits = known.contains(k.as_str());
                assert!(fits, "{id}: concept {k:?} is not one of system design");
            }
            assert!(l.checks.len() >= 3, "{id}: at least 3 checks are wanted");
            let mut ids = HashSet::new();
            for k in &l.checks {
                let at = format!("{id}/{}", k.id);
                let asks = !k.question.trim().is_empty();
                assert!(!k.id.is_empty() && ids.insert(&k.id) && asks, "{at}");
                match k.kind.as_str() {
                    "choice" => {
                        let n = k.options.len();
                        let fits = (2..=5).contains(&n) && k.correct < n;
                        assert!(fits, "{at}: a choice needs 2 to 5 options and a right one");
                        let said = k.options.iter().all(|o| full(&[&o.text, &o.why]));
                        assert!(said, "{at}: every option needs its text and why");
                    }
                    "order" => {
                        let fits = (3..=7).contains(&k.items.len()) && !k.why.is_empty();
                        assert!(fits, "{at}: an order needs 3 to 7 items and a why");
                    }
                    "estimate" => assert!(
                        k.value > 0.0
                            && (1.1..=10.0).contains(&k.factor)
                            && full(&[&k.unit, &k.worked]),
                        "{at}: an estimate needs a value, a factor from 1.1 to 10, a unit and \
                         the worked calculation"
                    ),
                    other => panic!("{at}: there is no kind {other:?}"),
                }
            }
        }
    }
    assert!(count >= 8, "{count} lessons; at least 8 (SC-001)");
    // No file that the course does not name.
    let lessons = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/lessons");
    for file in std::fs::read_dir(lessons).unwrap() {
        let path = file.unwrap().path();
        let id = path.file_stem().unwrap().to_str().unwrap();
        assert!(seen.contains(id), "{id} belongs to no part");
    }
}

const KINDS: [&str; 12] = [
    "client",
    "dns",
    "cdn",
    "load_balancer",
    "service",
    "cache",
    "database",
    "queue",
    "object_storage",
    "worker",
    "search_index",
    "external",
];

const STEPS: [&str; 7] = [
    "requirements",
    "estimates",
    "api",
    "data",
    "diagram",
    "deep",
    "tradeoffs",
];

#[derive(Deserialize)]
struct Example {
    v: i64,
    steps: HashMap<String, String>,
    diagram: Diagram,
}

#[derive(Deserialize)]
struct Diagram {
    boxes: Vec<Part>,
    arrows: Vec<Arrow>,
}

#[derive(Debug, Deserialize)]
struct Part {
    id: String,
    kind: String,
    label: String,
    #[serde(default)]
    db: String,
}

#[derive(Debug, Deserialize)]
struct Arrow {
    from: String,
    to: String,
}

/// SC-001, FR-002, FR-003: four tasks, each complete, with a rubric whose must-haves point to
/// lessons of the course, and an example that fits the task's own limits.
#[test]
fn every_task_is_complete() {
    let c = load();
    let known = known();
    let mut count = 0;
    let entries = c.course.parts.iter().flat_map(|p| &p.entries);
    for (id, task) in entries.filter_map(|id| Some((id, c.tasks.get(id)?))) {
        count += 1;
        let (must, may) = (task.functional.len(), task.non_functional.len());
        assert!(
            full(&[&task.title, &task.summary, &task.product]) && must >= 2 && may >= 2,
            "{id}: title, summary, product or requirements missing"
        );
        for step in STEPS {
            let prompt = task.prompts.get(step).is_some_and(|p| !p.is_empty());
            assert!(prompt, "{id}: no prompt for the step {step}");
        }
        let limits = task.limits;
        assert!(
            (8..=30).contains(&limits.boxes) && (limits.boxes..=50).contains(&limits.arrows),
            "{id}: {limits:?}"
        );
        for k in &task.concepts {
            let fits = known.contains(k.as_str());
            assert!(fits, "{id}: concept {k:?} is not one of system design");
        }
        let mut ids = HashSet::new();
        for r in &task.rubric {
            let complete = full(&[&r.id, &r.text]) && ids.insert(&r.id);
            assert!(complete, "{id}: rubric point {:?}", r.id);
            let there = c.lessons.contains_key(&r.lesson);
            assert!(there, "{id}/{}: {:?} is no lesson", r.id, r.lesson);
        }
        let musts = task.rubric.iter().filter(|r| r.must).count();
        let points = task.rubric.len();
        let fits = musts >= 3 && points <= 12;
        assert!(fits, "{id}: {musts} must-haves of {points} points");

        let ex: Example = serde_json::from_str(task.example.get()).unwrap();
        let (boxes, arrows) = (&ex.diagram.boxes, &ex.diagram.arrows);
        assert!(
            ex.v == 1
                && ex.steps.len() >= 5
                && (4..=limits.boxes).contains(&boxes.len())
                && arrows.len() <= limits.arrows,
            "{id}: the example has {} steps, {} boxes and {} arrows",
            ex.steps.len(),
            boxes.len(),
            arrows.len()
        );
        let mut drawn = HashSet::new();
        for b in boxes {
            assert!(
                drawn.insert(&b.id)
                    && KINDS.contains(&b.kind.as_str())
                    && !b.label.is_empty()
                    && (b.db.is_empty() || b.kind == "database"),
                "{id}: {b:?}"
            );
        }
        for a in arrows {
            let fits = drawn.contains(&a.from) && drawn.contains(&a.to);
            assert!(fits, "{id}: {a:?}");
        }
    }
    assert!(count >= 4, "{count} tasks; the first part needs 4 (SC-001)");
}

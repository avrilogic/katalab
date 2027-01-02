//! FR-001 to FR-003: every exercise is complete, names known concepts of its area, and is
//! either a program with an expected end or a function with a harness.

use std::collections::{HashMap, HashSet};

use katalab_content::asm::load;
use katalab_content::exercises::concepts;

#[test]
fn every_exercise_is_complete() {
    let (c, all) = load();
    let concepts = concepts().concepts.iter();
    let area: HashMap<&str, &str> = concepts.map(|k| (k.id.as_str(), k.area.as_str())).collect();
    let mut seen = HashSet::new();
    for l in &c.lessons {
        let named = !l.id.is_empty() && !l.name.is_empty() && !l.intro.trim().is_empty();
        let complete = named && !l.exercises.is_empty();
        assert!(complete, "lesson {:?} is not complete", l.id);
        for id in &l.exercises {
            assert!(seen.insert(id), "{id} is in the course twice");
            let e = &all[id];
            for text in [
                &e.title,
                &e.description,
                e.task.trim(),
                e.hint.trim(),
                &e.starter,
                &e.solution,
            ] {
                assert!(!text.is_empty(), "{id}: something is missing");
            }
            assert_ne!(e.starter, e.solution, "{id}");
            let main = e.concepts.first().and_then(|k| area.get(k.as_str()));
            let fits = main == Some(&"lowlevel") && e.concepts.len() <= 3;
            assert!(fits, "{id}: concepts {:?}", e.concepts);
            for k in &e.concepts {
                assert!(area.contains_key(k.as_str()), "{id}: unknown concept {k:?}");
            }
            if e.harness.is_empty() {
                let ends = e.exit.is_some() || !e.output.is_empty();
                assert!(ends, "{id}: no expected exit code or output");
                let starts = e.solution.contains("_start");
                assert!(starts, "{id}: a program without _start");
            } else {
                let has_main = e.harness.contains("int main(void)");
                assert!(has_main, "{id}: the harness has no main");
            }
        }
    }
    assert!(seen.len() >= 15 && all.len() == seen.len());
    for id in all.keys() {
        assert!(!id.contains(['/', ' ']), "id {id:?}");
    }
}

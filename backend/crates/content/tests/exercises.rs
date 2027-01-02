//! The collections are complete, and their tags are known.

use std::collections::HashSet;

use katalab_content::exercises::{all, concepts, explainers, load, tags};

#[test]
fn every_exercise_is_complete() {
    let ids: Vec<&str> = load().iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["rustlings", "clings"]);
    let mut seen = HashSet::new();
    for e in all() {
        let id = &e.id;
        assert!(seen.insert(id), "{id} exists twice");
        let has_both = !e.source.is_empty() && !e.solution.is_empty();
        assert!(has_both, "{id}: source or solution is missing");
        let says = !e.hint.is_empty() || !e.description.is_empty();
        assert!(says, "{id} has neither hint nor description");
    }
    assert_eq!(seen.len(), 95 + 80);
}

/// FR-002: one to three known concepts per exercise, and no tag for an exercise that does not
/// exist.
#[test]
fn every_tag_is_known() {
    let c = concepts();
    let areas: HashSet<&str> = c.areas.iter().map(|a| a.id.as_str()).collect();
    let mut known = HashSet::new();
    for k in &c.concepts {
        let complete = !k.name.is_empty() && !k.explanation.is_empty();
        assert!(
            known.insert(k.id.as_str()) && areas.contains(k.area.as_str()) && complete,
            "concept {:?}: twice, without a known area, a name or an explanation",
            k.id
        );
    }
    let mut ids = HashSet::new();
    for e in all() {
        ids.insert(e.id.as_str());
        let n = e.concepts.len();
        assert!((1..=3).contains(&n), "{} has {n} concepts", e.id);
        let mut seen = HashSet::new();
        for k in &e.concepts {
            let fits = known.contains(k.as_str()) && seen.insert(k);
            assert!(fits, "{}: concept {k:?} is unknown or named twice", e.id);
        }
    }
    for course in load() {
        for id in tags(&course.id).keys() {
            let there = ids.contains(format!("{}/{id}", course.id).as_str());
            assert!(there, "tags/{}.json names {id:?}", course.id);
        }
    }
    for x in explainers() {
        let n = x.concepts.len();
        assert!((1..=3).contains(&n), "explainer {} has {n} concepts", x.id);
        for k in &x.concepts {
            let fits = known.contains(k.as_str());
            assert!(fits, "explainer {}: concept {k:?} is unknown", x.id);
        }
    }
    assert!(tags("nothing").is_empty(), "a course without a tag file");
}

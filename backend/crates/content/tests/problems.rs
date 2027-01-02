//! FR-001 and FR-002: every problem is complete and fits its signature.

use std::collections::HashSet;

use katalab_content::exercises::concepts;
use katalab_content::problems::{LANGUAGES, TYPES, load};

#[test]
fn every_problem_is_complete() {
    let (c, all) = load();
    let concepts: HashSet<&str> = concepts().concepts.iter().map(|k| k.id.as_str()).collect();
    let mut patterns = HashSet::new();
    let mut count = 0;
    for pt in &c.patterns {
        for r in &pt.requires {
            let before = patterns.contains(r);
            assert!(
                before,
                "{} requires {r}, which does not come before it",
                pt.id
            );
        }
        patterns.insert(&pt.id);
        let intro = !pt.intro.trim().is_empty();
        assert!(intro, "pattern {} has no introduction", pt.id);
        for id in &pt.problems {
            count += 1;
            let p = &all[id];
            assert_eq!((&p.id, &p.pattern), (id, &pt.id));
            for text in [
                &p.title,
                &p.statement,
                &p.explanation,
                &p.limits,
                &p.classic,
                &p.function,
            ] {
                assert!(!text.is_empty(), "{id}: something is missing");
            }
            let difficulty = p.difficulty.as_str();
            let known = ["easy", "medium", "hard"].contains(&difficulty);
            assert!(known, "{id}: difficulty {difficulty:?}");
            for k in &p.concepts {
                assert!(concepts.contains(k.as_str()), "{id}: unknown concept {k:?}");
            }
            for a in p.params.iter().chain([&p.result]) {
                assert!(TYPES.contains(&a.kind.as_str()), "{id}: type {:?}", a.kind);
            }
            for (i, k) in p.cases.iter().enumerate() {
                let large = !k.generate.is_empty();
                let args = if large {
                    k.generate.len()
                } else {
                    k.args.len()
                };
                let fits = args == p.params.len() && k.expected.is_some();
                let sized = large != k.size.is_empty();
                assert!(fits && sized, "{id} case {i} does not fit the signature");
            }
            let examples = p.cases.iter().filter(|k| k.example).count();
            assert!(
                (2..=3).contains(&examples) && p.cases.len() >= 7,
                "{id}: {examples} examples of {} cases",
                p.cases.len()
            );
            // All five languages are required.
            assert_eq!(p.langs, LANGUAGES.map(|(l, _)| l), "{id}");
            for l in &p.langs {
                for text in [&p.starter[l], &p.solution[l]] {
                    assert!(!text.is_empty(), "{id}: no starter or solution in {l}");
                    let clean = !text.contains("//go:build ignore");
                    assert!(clean, "{id}: {l} shows what only the go command needs");
                }
            }
        }
    }
    assert!(count >= 54 && all.len() == count, "{count} problems");
}

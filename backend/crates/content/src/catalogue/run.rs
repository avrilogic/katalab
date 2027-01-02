//! Tells module `run` how the built-in exercises are checked.

use std::collections::HashMap;
use std::sync::Arc;

use katalab_core::run::{self, Exercise, Json, Param, Type};

use crate::{RawValue, asm, exercises, problems};

/// The exercises by id.
#[derive(Clone, Debug, Default)]
pub struct Catalogue(HashMap<String, Exercise>);

impl run::Catalogue for Catalogue {
    fn exercise(&self, id: &str) -> Option<Exercise> {
        self.0.get(id).cloned()
    }
}

/// The built-in exercises.
pub fn embedded() -> Catalogue {
    let mut all = HashMap::new();
    let mut add = |e: Exercise| all.insert(e.id.clone(), e);
    for e in exercises::all() {
        add(Exercise {
            id: e.id.clone(),
            language: e.language.clone(),
            has_tests: e.has_tests,
            strict_lints: e.strict_lints,
            files: e.files.clone(),
            relax: e.relax.clone(),
            problem: None,
        });
    }
    let (course, exercises) = asm::load();
    for id in course.lessons.iter().flat_map(|l| &l.exercises) {
        add(Exercise {
            id: format!("{}/{id}", course.id),
            language: "asm".to_owned(),
            files: exercises[id].files(),
            ..Exercise::default()
        });
    }
    let (course, problems) = problems::load();
    for id in course.patterns.iter().flat_map(|pt| &pt.problems) {
        let p = &problems[id];
        let how = Arc::new(problem(p));
        for language in &p.langs {
            add(Exercise {
                id: problem_exercise(&course.id, id, language),
                language: language.clone(),
                problem: Some(how.clone()),
                ..Exercise::default()
            });
        }
    }
    Catalogue(all)
}

/// The exercise id of a problem in one language: works, runs and solved states hang on it.
pub fn problem_exercise(course: &str, problem: &str, language: &str) -> String {
    format!("{course}/{problem}/{language}")
}

/// How `run` checks a problem.
pub fn problem(p: &problems::Problem) -> run::Problem {
    let param = |x: &problems::Param| Param {
        name: x.name.clone(),
        kind: Type::parse(&x.kind).unwrap_or_else(|| panic!("{}: unknown type {:?}", p.id, x.kind)),
    };
    run::Problem {
        function: p.function.clone(),
        params: p.params.iter().map(param).collect(),
        result: param(&p.result),
        any_order: p.any_order,
        cases: p.cases.iter().map(case).collect(),
        limits_ms: p.limits_ms.clone(),
        complexity: p.complexity.clone(),
    }
}

fn case(c: &problems::Case) -> run::Case {
    run::Case {
        args: c.args.iter().map(|a| json(a)).collect(),
        expected: c.expected.as_deref().map(json).unwrap_or_default(),
        example: c.example,
        showable: c.showable,
        generate: c.generate.iter().map(made).collect(),
        size: c.size.clone(),
    }
}

fn made(g: &problems::Gen) -> run::Gen {
    if g.text > 0 {
        return run::Gen::Text {
            length: g.text,
            alphabet: g.alphabet.clone(),
            seed: g.seed,
        };
    }
    if g.ints > 0 {
        return run::Gen::Ints {
            count: g.ints,
            min: g.min,
            max: g.max,
            seed: g.seed,
        };
    }
    run::Gen::Value(g.value.as_deref().map(json).unwrap_or_default())
}

fn json(raw: &RawValue) -> Json {
    let text = raw.get();
    Json::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

#[cfg(test)]
mod tests {
    use katalab_core::run::Catalogue as _;

    use super::*;

    #[test]
    fn what_is_built_in() {
        let c = embedded();
        let e = c.exercise("rustlings/if1").unwrap();
        assert!(e.language == "rust" && e.has_tests);
        assert_eq!(c.exercise("rustlings/async1").unwrap().files.len(), 3);
        // What is no exercise is not found.
        assert!(c.exercise("rustlings/../index").is_none());
        let problems = c.0.values().filter_map(|e| e.problem.as_ref());
        assert!(problems.clone().count() > 0);
        for p in problems {
            let whole = |c: &run::Case| match c.generate.is_empty() {
                true => c.args.len() == p.params.len(),
                false => c.generate.len() == p.params.len(),
            };
            assert!(p.cases.iter().all(whole), "{}", p.function);
        }
    }
}

//! The courses as the module `course` knows them.

use std::collections::HashMap;

use katalab_core::course::{
    Area, Catalogue, Check, CheckKind, Choice, Concept, Course, DesignLesson, DesignStep,
    DesignTask, EMPTY_DESIGN, Example, Exercise, Explainer, Lesson, Problem, RubricPoint, STEPS,
};

use crate::{RawValue, asm, design, exercises, problems};

/// The courses that are built into the binary.
pub struct Embedded {
    courses: Vec<Course>,
    by_id: HashMap<String, Exercise>,
    areas: Vec<Area>,
    concepts: Vec<Concept>,
    explainers: Vec<Explainer>,
}

impl Catalogue for Embedded {
    fn courses(&self) -> &[Course] {
        &self.courses
    }

    fn concepts(&self) -> (&[Area], &[Concept]) {
        (&self.areas, &self.concepts)
    }

    fn explainers(&self) -> &[Explainer] {
        &self.explainers
    }

    fn exercise(&self, id: &str) -> Option<&Exercise> {
        self.by_id.get(id)
    }
}

/// The built-in courses.
pub fn embedded() -> Embedded {
    let mut courses: Vec<Course> = exercises::load().iter().map(collection).collect();
    courses.push(assembly());
    let system_design = system_design();
    let opened = courses.iter().chain([&system_design]);
    let opened = opened.flat_map(|c| &c.lessons).flat_map(|l| &l.exercises);
    let mut by_id: HashMap<String, Exercise> = opened.map(|e| (e.id.clone(), e.clone())).collect();
    courses.push(algorithms(&mut by_id));
    courses.push(system_design);

    let all = exercises::concepts();
    let areas = all.areas.iter().map(|a| Area {
        id: a.id.clone(),
        name: a.name.clone(),
        about: a.about.clone(),
    });
    let concepts = all.concepts.iter().map(|k| Concept {
        id: k.id.clone(),
        name: k.name.clone(),
        area: k.area.clone(),
        explanation: k.explanation.clone(),
    });
    let explainers = exercises::explainers().iter().map(|x| Explainer {
        id: x.id.clone(),
        concepts: x.concepts.clone(),
    });
    Embedded {
        courses,
        by_id,
        areas: areas.collect(),
        concepts: concepts.collect(),
        explainers: explainers.collect(),
    }
}

/// What is said of the courses that are our own.
fn ours(kind: &str) -> Course {
    Course {
        kind: kind.into(),
        license: "AGPL-3.0-or-later".into(),
        credits: "Written for KataLab".into(),
        ..Course::default()
    }
}

fn collection(c: &exercises::Course) -> Course {
    let exercise = |l: &exercises::Lesson, e: &exercises::Exercise| Exercise {
        id: e.id.clone(),
        name: e.name.clone(),
        language: e.language.clone(),
        description: e.description.clone(),
        hint: e.hint.clone(),
        intro: l.intro.clone(),
        source: e.source.clone(),
        solution: e.solution.clone(),
        concepts: e.concepts.clone(),
        ..Exercise::default()
    };
    let lessons = c.lessons.iter().map(|l| Lesson {
        id: l.id.clone(),
        name: l.name.clone(),
        intro: l.intro.clone(),
        exercises: l.exercises.iter().map(|e| exercise(l, e)).collect(),
        requires: Vec::new(),
    });
    Course {
        kind: "exercises".into(),
        id: c.id.clone(),
        name: c.name.clone(),
        description: c.description.clone(),
        language: c.language.clone(),
        origin: c.origin.clone(),
        license: c.license.clone(),
        credits: c.credits.clone(),
        lessons: lessons.collect(),
    }
}

/// The assembly course: exercises like those of Clings, in x86-64 assembly (spec 011).
fn assembly() -> Course {
    let (c, all) = asm::load();
    let exercise = |id: &String| {
        let e = &all[id];
        Exercise {
            id: format!("{}/{id}", c.id),
            name: e.title.clone(),
            language: "asm".into(),
            description: e.description.clone(),
            hint: e.hint.clone(),
            intro: e.task.clone(),
            source: e.starter.clone(),
            solution: e.solution.clone(),
            concepts: e.concepts.clone(),
            ..Exercise::default()
        }
    };
    let lessons = c.lessons.iter().map(|l| Lesson {
        id: l.id.clone(),
        name: l.name.clone(),
        intro: l.intro.clone(),
        exercises: l.exercises.iter().map(exercise).collect(),
        requires: Vec::new(),
    });
    Course {
        id: c.id.clone(),
        name: c.name.clone(),
        description: c.description.clone(),
        language: "asm".into(),
        lessons: lessons.collect(),
        ..ours("exercises")
    }
}

/// The algorithms course: one summary per problem in its pattern, and one exercise per problem
/// and language, which goes into `by_id` (spec 009).
fn algorithms(by_id: &mut HashMap<String, Exercise>) -> Course {
    let (c, all) = problems::load();
    let mut exercise = |id: &String| {
        let p = &all[id];
        let problem = problem(p);
        for l in &p.langs {
            let v = Exercise {
                id: problem.variant(&c.id, l),
                name: p.title.clone(),
                language: l.clone(),
                intro: p.statement.clone(),
                source: p.starter[l].clone(),
                solution: p.solution[l].clone(),
                concepts: p.concepts.clone(),
                problem: Some(problem.clone()),
                ..Exercise::default()
            };
            by_id.insert(v.id.clone(), v);
        }
        Exercise {
            id: format!("{}/{id}", c.id),
            name: p.title.clone(),
            description: p.classic.clone(),
            intro: p.statement.clone(),
            concepts: p.concepts.clone(),
            problem: Some(problem),
            ..Exercise::default()
        }
    };
    let lessons = c.patterns.iter().map(|pt| Lesson {
        id: pt.id.clone(),
        name: pt.name.clone(),
        intro: pt.intro.clone(),
        exercises: pt.problems.iter().map(&mut exercise).collect(),
        requires: pt.requires.clone(),
    });
    Course {
        id: c.id.clone(),
        name: c.name.clone(),
        description: c.description.clone(),
        lessons: lessons.collect(),
        ..ours("problems")
    }
}

fn problem(p: &problems::Problem) -> Problem {
    let examples = p.cases.iter().filter(|k| k.example).map(|k| {
        let args = p.params.iter().zip(&k.args);
        let args = args.map(|(param, a)| format!("{} = {}", param.name, compact(a)));
        Example {
            input: args.collect::<Vec<_>>().join("\n"),
            expected: k.expected.as_deref().map(compact).unwrap_or_default(),
            explanation: k.explanation.clone(),
        }
    });
    Problem {
        id: p.id.clone(),
        title: p.title.clone(),
        difficulty: p.difficulty.clone(),
        classic: p.classic.clone(),
        limits: p.limits.clone(),
        languages: p.langs.clone(),
        examples: examples.collect(),
        explanation: p.explanation.clone(),
    }
}

/// The system design course: parts of lessons and tasks (spec 010).
fn system_design() -> Course {
    let all = design::load();
    let c = &all.course;
    let entry = |id: &String| {
        let to = Exercise {
            id: format!("{}/{id}", c.id),
            ..Exercise::default()
        };
        if let Some(t) = all.tasks.get(id) {
            return Some(Exercise {
                name: t.title.clone(),
                description: t.summary.clone(),
                concepts: t.concepts.clone(),
                source: EMPTY_DESIGN.into(),
                task: Some(task(t)),
                ..to
            });
        }
        let l = all.lessons.get(id)?;
        Some(Exercise {
            name: l.title.clone(),
            description: l.question.clone(),
            intro: l.more.clone(),
            concepts: l.concepts.clone(),
            lesson: Some(lesson(l)),
            ..to
        })
    };
    let lessons = c.parts.iter().map(|p| Lesson {
        id: p.id.clone(),
        name: p.name.clone(),
        intro: p.intro.clone(),
        exercises: p.entries.iter().filter_map(entry).collect(),
        requires: Vec::new(),
    });
    Course {
        id: c.id.clone(),
        name: c.name.clone(),
        description: c.description.clone(),
        lessons: lessons.collect(),
        ..ours("design")
    }
}

fn lesson(l: &design::Lesson) -> DesignLesson {
    let option = |o: &design::Choice| Choice {
        text: o.text.clone(),
        why: o.why.clone(),
    };
    let checks = l.checks.iter().map(|k| Check {
        id: k.id.clone(),
        kind: CheckKind::parse(&k.kind)
            .unwrap_or_else(|| panic!("{}/{}: there is no kind {:?}", l.id, k.id, k.kind)),
        question: k.question.clone(),
        options: k.options.iter().map(option).collect(),
        correct: k.correct,
        items: k.items.clone(),
        value: k.value,
        factor: k.factor,
        unit: k.unit.clone(),
        worked: k.worked.clone(),
        why: k.why.clone(),
    });
    DesignLesson {
        question: l.question.clone(),
        summary: l.summary.clone(),
        rule: l.rule.clone(),
        checks: checks.collect(),
    }
}

fn task(t: &design::Task) -> DesignTask {
    let steps = STEPS.map(|(id, title)| DesignStep {
        id: id.into(),
        title: title.into(),
        prompt: t.prompts.get(id).cloned().unwrap_or_default(),
    });
    let rubric = t.rubric.iter().map(|p| RubricPoint {
        id: p.id.clone(),
        text: p.text.clone(),
        must: p.must,
        lesson: p.lesson.clone(),
    });
    DesignTask {
        product: t.product.clone(),
        functional: t.functional.clone(),
        non_functional: t.non_functional.clone(),
        steps: steps.into(),
        max_boxes: t.limits.boxes,
        max_arrows: t.limits.arrows,
        rubric: rubric.collect(),
        example: compact(&t.example),
    }
}

/// The JSON without the space between its parts; what it says stays as it is written.
fn compact(raw: &RawValue) -> String {
    let (mut quoted, mut escaped) = (false, false);
    let keep = |c: &char| {
        let text = quoted;
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = quoted,
            '"' => quoted = !quoted,
            _ => {}
        }
        text || !c.is_ascii_whitespace()
    };
    raw.get().chars().filter(keep).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compacted() {
        let raw = "{ \"a b\" : [1, 2.50,\n\t\"x \\\" y\\\\\" , null] , \"\\u0041\": 1e3 }";
        let raw = RawValue::from_string(raw.into()).unwrap();
        let want = r#"{"a b":[1,2.50,"x \" y\\",null],"\u0041":1e3}"#;
        assert_eq!(compact(&raw), want);
    }

    /// What is saved hangs on the ids.
    #[test]
    fn everything_has_its_place() {
        let c = embedded();
        let ids: Vec<&str> = c.courses().iter().map(|c| c.id.as_str()).collect();
        let want = [
            "rustlings",
            "clings",
            "assembly",
            "algorithms",
            "system-design",
        ];
        assert_eq!(ids, want);
        for c_ in c.courses() {
            for e in c_.lessons.iter().flat_map(|l| &l.exercises) {
                assert!(e.id.starts_with(&format!("{}/", c_.id)), "{}", e.id);
                let Some(p) = &e.problem else {
                    assert_eq!(c.exercise(&e.id), Some(e));
                    continue;
                };
                // A problem is opened in a language.
                assert!(c.exercise(&e.id).is_none(), "{}", e.id);
                for l in &p.languages {
                    let id = p.variant(&c_.id, l);
                    let v = c.exercise(&id).unwrap();
                    assert_eq!((&v.id, &v.language, &v.problem), (&id, l, &e.problem));
                }
            }
        }
        assert!(c.exercise("rustlings/none").is_none());
    }
}

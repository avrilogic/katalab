//! Gives the concept map the concepts and tags that are built into the program.

use std::collections::{BTreeMap, HashMap, HashSet};

use katalab_core::practice::{self, Concept, Exercise, Explainer, Language, Tag};

use crate::{asm, design, exercises, problems};

/// Of a lesson and of a design task of system design.
const LESSON_MINUTES: i32 = 6;
const TASK_MINUTES: i32 = 30;

/// Of a problem by its difficulty.
fn problem_minutes(difficulty: &str) -> i32 {
    match difficulty {
        "easy" => 10,
        "medium" => 15,
        "hard" => 20,
        _ => 0,
    }
}

#[derive(Default)]
pub struct Catalogue {
    concepts: Vec<Concept>,
    areas: Vec<String>,
    tags: BTreeMap<String, Vec<Tag>>,
    exists: HashSet<String>,
    /// Leads a problem in one language to the problem.
    counts_for: HashMap<String, String>,
    exercises: Vec<Exercise>,
    explainers: Vec<Explainer>,
}

/// The built-in concepts and tags.
pub fn embedded() -> Catalogue {
    let mut c = Catalogue::default();
    for k in &exercises::concepts().concepts {
        c.concepts.push(Concept {
            id: k.id.clone(),
            name: k.name.clone(),
            area: k.area.clone(),
        });
        if !c.areas.contains(&k.area) {
            c.areas.push(k.area.clone());
        }
    }
    for course in exercises::load() {
        for e in course.lessons.iter().flat_map(|l| &l.exercises) {
            c.add(Exercise {
                id: e.id.clone(),
                name: e.name.clone(),
                course: course.id.clone(),
                course_name: course.name.clone(),
                language: Some(Language::parse(&course.language)),
                quiz: e.name.starts_with("quiz"),
                concepts: e.concepts.clone(),
                ..Default::default()
            });
        }
    }
    c.assembly();
    c.problems();
    c.design();
    let pages = exercises::explainers().iter().map(|x| Explainer {
        id: x.id.clone(),
        concepts: x.concepts.clone(),
    });
    c.explainers.extend(pages);
    c
}

impl Catalogue {
    /// Notes one exercise with its tags.
    fn add(&mut self, e: Exercise) {
        self.exists.insert(e.id.clone());
        let tags = e.concepts.iter().enumerate().map(|(i, k)| Tag {
            concept: k.clone(),
            main: i == 0,
        });
        if !e.concepts.is_empty() {
            self.tags.insert(e.id.clone(), tags.collect());
        }
        self.exercises.push(e);
    }

    /// Adds the assembly course; it is in no language of the profile's choice, as algorithms
    /// is (spec 011).
    fn assembly(&mut self) {
        let (course, all) = asm::load();
        for id in course.lessons.iter().flat_map(|l| &l.exercises) {
            let e = &all[id];
            self.add(Exercise {
                id: format!("{}/{id}", course.id),
                name: e.title.clone(),
                course: course.id.clone(),
                course_name: course.name.clone(),
                no_review: true,
                concepts: e.concepts.clone(),
                ..Default::default()
            });
        }
    }

    /// Adds the algorithms course: one exercise per problem, whatever language it is solved
    /// in (spec 009 FR-012).
    fn problems(&mut self) {
        let (course, all) = problems::load();
        for id in course.patterns.iter().flat_map(|p| &p.problems) {
            let p = &all[id];
            let problem = format!("{}/{id}", course.id);
            for l in &p.langs {
                let version = format!("{problem}/{l}");
                self.exists.insert(version.clone());
                self.counts_for.insert(version, problem.clone());
            }
            self.add(Exercise {
                id: problem,
                name: p.title.clone(),
                course: course.id.clone(),
                course_name: course.name.clone(),
                minutes: problem_minutes(&p.difficulty),
                no_review: true,
                concepts: p.concepts.clone(),
                ..Default::default()
            });
        }
    }

    /// Adds the lessons and tasks of system design (spec 010).
    fn design(&mut self) {
        let all = design::load();
        for id in all.course.parts.iter().flat_map(|p| &p.entries) {
            let (title, minutes, concepts) = if let Some(t) = all.tasks.get(id) {
                (&t.title, TASK_MINUTES, &t.concepts)
            } else if let Some(l) = all.lessons.get(id) {
                (&l.title, LESSON_MINUTES, &l.concepts)
            } else {
                continue;
            };
            self.add(Exercise {
                id: format!("{}/{id}", all.course.id),
                name: title.clone(),
                course: all.course.id.clone(),
                course_name: all.course.name.clone(),
                minutes,
                no_review: true,
                concepts: concepts.clone(),
                ..Default::default()
            });
        }
    }
}

impl practice::Catalogue for Catalogue {
    fn concepts(&self) -> &[Concept] {
        &self.concepts
    }

    fn tags(&self) -> &BTreeMap<String, Vec<Tag>> {
        &self.tags
    }

    fn exists(&self, exercise: &str) -> bool {
        self.exists.contains(exercise)
    }

    fn counts_for<'a>(&'a self, exercise: &'a str) -> &'a str {
        self.counts_for.get(exercise).map_or(exercise, |to| to)
    }

    fn areas(&self) -> &[String] {
        &self.areas
    }

    fn exercises(&self) -> &[Exercise] {
        &self.exercises
    }

    fn explainers(&self) -> &[Explainer] {
        &self.explainers
    }
}

#[cfg(test)]
mod tests {
    use katalab_core::practice::Catalogue as _;

    use super::*;

    /// Every problem of the algorithms course and every lesson and task of system design is
    /// on the map, with its main concept in its own area (spec 008).
    #[test]
    fn algorithms_and_design_on_the_map() {
        let c = embedded();
        let area = |concept: &String| {
            let found = c.concepts().iter().find(|k| k.id == *concept);
            found.map(|k| k.area.as_str())
        };
        let mut count = BTreeMap::new();
        for e in c.exercises() {
            let want = match e.course.as_str() {
                "algorithms" => "algorithms",
                "system-design" => "design",
                _ => continue,
            };
            *count.entry(e.course.as_str()).or_insert(0) += 1;
            assert!((1..=3).contains(&e.concepts.len()), "{e:?}");
            assert_eq!(area(&e.concepts[0]), Some(want), "{e:?}");
            assert!(e.language.is_none() && e.no_review && e.minutes > 0);
            assert_eq!(c.tags()[&e.id].len(), e.concepts.len(), "{e:?}");
        }
        assert_eq!(count, [("algorithms", 150), ("system-design", 15)].into());
        for a in ["algorithms", "design"] {
            assert!(c.areas().iter().any(|x| x == a), "no area {a}");
        }
    }

    /// A run in one language counts for the problem; other exercises for themselves.
    #[test]
    fn what_counts_for_what() {
        let c = embedded();
        for (of, want) in [
            ("algorithms/anagram-tags/rust", "algorithms/anagram-tags"),
            ("algorithms/anagram-tags/python", "algorithms/anagram-tags"),
            ("algorithms/anagram-tags", "algorithms/anagram-tags"),
            ("system-design/caching", "system-design/caching"),
        ] {
            assert_eq!(c.counts_for(of), want);
            assert!(c.exists(of), "{of}");
        }
        for e in c.exercises() {
            if e.id.starts_with("rustlings/") {
                assert_eq!(c.counts_for(&e.id), e.id);
            }
        }
    }
}

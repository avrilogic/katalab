//! The use cases on a shelf, which is catalogue and store.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use super::service::proceed;
use super::*;
use crate::kernel::{Actor, Clock, Duration, Kind, Result, Time, Uuid, async_trait, refusal};

pub(super) const NOON: Time = time::macros::datetime!(2026-12-13 12:00 UTC);

pub(super) fn ex(id: &str) -> Exercise {
    Exercise {
        id: id.into(),
        source: format!("original {id}"),
        solution: "solution".into(),
        ..Exercise::default()
    }
}

#[test]
fn what_comes_next() {
    let list = [ex("1"), ex("2"), ex("3")];
    let list: Vec<&Exercise> = list.iter().collect();
    for (solved, last, want) in [
        ("", None, Some("1")),
        ("", Some(1), Some("2")),
        ("2", Some(1), Some("3")),
        ("3", Some(2), Some("1")),
        ("1 3", Some(2), Some("2")),
        ("1 2 3", Some(0), None),
    ] {
        let states = solved.split_whitespace().map(|id| (id, State::Solved));
        let got = proceed(&list, &states.collect(), last);
        assert_eq!(got, want, "solved {solved:?}, last {last:?}");
    }
}

/// A catalogue, and a store whose writes can be overtaken.
struct Shelf {
    courses: Vec<Course>,
    exercises: Vec<Exercise>,
    within: Mutex<Within>,
}

#[derive(Default)]
struct Within {
    works: HashMap<String, Data>,
    overtake: usize,
}

impl Shelf {
    fn new(courses: Vec<Course>) -> Arc<Shelf> {
        let lessons = courses.iter().flat_map(|c| &c.lessons);
        let exercises = lessons.flat_map(|l| l.exercises.clone()).collect();
        Arc::new(Shelf {
            courses,
            exercises,
            within: Mutex::default(),
        })
    }

    fn is(&self) -> MutexGuard<'_, Within> {
        self.within.lock().unwrap()
    }
}

impl Catalogue for Shelf {
    fn courses(&self) -> &[Course] {
        &self.courses
    }
    fn concepts(&self) -> (&[Area], &[Concept]) {
        (&[], &[])
    }
    fn explainers(&self) -> &[Explainer] {
        &[]
    }
    fn exercise(&self, id: &str) -> Option<&Exercise> {
        self.exercises.iter().find(|e| e.id == id)
    }
}

#[async_trait]
impl Store for Shelf {
    async fn get(&self, _: &Actor, e: &Exercise) -> Result<Work> {
        let found = self.is().works.get(&e.id).cloned();
        Ok(found.map_or_else(|| Work::new(e), |d| Work::restore(e, d)))
    }

    async fn list(&self, _: &Actor) -> Result<HashMap<String, Data>> {
        Ok(self.is().works.clone())
    }

    async fn save(&self, _: &Actor, w: &Work) -> Result<Work> {
        let mut s = self.is();
        let overtaken = s.overtake > 0;
        s.overtake -= usize::from(overtaken);
        let id = &w.data().exercise_id;
        let stored = s.works.entry(id.clone()).or_default();
        if overtaken {
            stored.exercise_id = id.clone();
            stored.source = "typed meanwhile".into();
            stored.version += 1;
        }
        if stored.version != w.data().version {
            return Err(refusal(Kind::Conflict, "newer"));
        }
        let w = w.saved();
        *stored = w.data().clone();
        Ok(w)
    }

    async fn forget_guest(&self, _: &Actor) -> Result<()> {
        Ok(())
    }
}

fn course(id: &str, exercises: Vec<Exercise>) -> Course {
    Course {
        id: id.into(),
        lessons: vec![Lesson {
            exercises,
            ..Lesson::default()
        }],
        ..Course::default()
    }
}

fn two_courses() -> Vec<Course> {
    vec![
        course("a", vec![ex("a/1"), ex("a/2")]),
        course("b", vec![ex("b/1")]),
    ]
}

fn me() -> Actor {
    Actor {
        id: Uuid::from_u128(1),
        ..Actor::default()
    }
}

fn guest() -> Actor {
    Actor {
        id: Uuid::from_u128(2),
        guest: true,
        ..Actor::default()
    }
}

fn service(shelf: &Arc<Shelf>, now: Clock) -> Service {
    Service::new(shelf.clone(), shelf.clone(), now)
}

/// Each look at it is a second later.
fn ticking() -> Clock {
    let now = Mutex::new(NOON);
    Arc::new(move || {
        let mut now = now.lock().unwrap();
        *now += Duration::SECOND;
        *now
    })
}

#[tokio::test]
async fn learning() {
    let (me, shelf) = (me(), Shelf::new(two_courses()));
    let s = service(&shelf, ticking());

    let o = s.overview(&me).await.unwrap();
    assert_eq!((o.latest, o.proceed["a"]), ("", "a/1"));
    assert_eq!(o.states["a/1"], State::Untouched);
    let w = s.save(&me, "a/1", "mine", 0).await.unwrap();
    assert_eq!(w.data().version, 1);
    let again = s.save(&me, "a/1", "mine", 1).await.unwrap();
    assert_eq!(again.data().version, 1, "the same text is no new version");
    let old = s.save(&me, "a/1", "from elsewhere", 0).await.unwrap_err();
    assert!(old.is(Kind::Conflict));
    assert_eq!(old.to_string(), "there is a newer version of your code");

    // Typing goes on while the run succeeds: both must survive.
    shelf.is().overtake = 2;
    s.solved(&me, "a/1").await.unwrap();
    let d = shelf.is().works["a/1"].clone();
    assert!(d.solved_at.is_some());
    assert_eq!((d.source.as_str(), d.version), ("typed meanwhile", 3));
    s.solved(&me, "b/1").await.unwrap();
    let o = s.overview(&me).await.unwrap();
    assert_eq!((o.latest, o.proceed["a"]), ("b", "a/2"));
    assert_eq!(o.states["a/1"], State::Solved);
    assert!(!o.proceed.contains_key("b"), "course b is done");

    let no = s.save(&guest(), "a/1", "x", 0).await.unwrap_err();
    assert!(no.is(Kind::Precondition));
    let none = s.open(&me, "none").await.unwrap_err();
    assert!(none.is(Kind::NotFound));
    assert_eq!(none.to_string(), r#"there is no exercise "none""#);

    // Who is overtaken again and again gives up.
    shelf.is().overtake = 5;
    let no = s.solved(&me, "a/2").await.unwrap_err();
    assert!(no.is(Kind::Conflict));
    assert_eq!(shelf.is().overtake, 0);
}

#[derive(Default)]
struct Herald(Mutex<Vec<Data>>);

impl Announcer for Herald {
    fn changed(&self, _: &Actor, w: &Work) {
        self.0.lock().unwrap().push(w.data().clone());
    }
}

#[tokio::test]
async fn changes_are_announced() {
    let (me, shelf) = (me(), Shelf::new(two_courses()));
    let herald = Arc::new(Herald::default());
    let mut s = service(&shelf, Arc::new(|| NOON));
    s.announcer = Some(herald.clone());

    s.save(&me, "a/1", "mine", 0).await.unwrap();
    s.save(&me, "a/1", "mine", 1).await.unwrap();
    let old = s.save(&me, "a/1", "old", 0).await.unwrap_err();
    assert!(old.is(Kind::Conflict));
    s.solved(&me, "a/1").await.unwrap();
    s.solved(&guest(), "a/2").await.unwrap();
    // The save, then the success; not the unchanged text, the refusal or the guest.
    let heard = herald.0.lock().unwrap();
    assert_eq!(heard.len(), 2);
    assert_eq!((heard[0].version, heard[0].source.as_str()), (1, "mine"));
    assert!(heard[0].solved_at.is_none() && heard[1].solved_at.is_some());
}

/// A problem counts once, in any language, and is offered in those that are checked now.
#[tokio::test]
async fn a_problem_in_its_languages() {
    let problem = Problem {
        id: "p".into(),
        languages: ["rust", "c", "go"].map(String::from).to_vec(),
        explanation: "why".into(),
        ..Problem::default()
    };
    let entry = |id: &str| Exercise {
        problem: Some(problem.clone()),
        ..ex(id)
    };
    let mut algorithms = course("x", vec![entry("x/p")]);
    algorithms.kind = "problems".into();
    let mut assembly = course("asm", vec![ex("asm/1")]);
    assembly.language = "asm".into();
    let mut shelf = Arc::into_inner(Shelf::new(vec![algorithms, assembly])).unwrap();
    let languages = ["x/p/rust", "x/p/c", "x/p/go"];
    shelf.exercises.extend(languages.map(entry));
    let (me, shelf) = (me(), Arc::new(shelf));
    let mut s = service(&shelf, ticking());
    assert_eq!(s.overview(&me).await.unwrap().courses.len(), 2);
    s.languages = Some(Arc::new(|| {
        Box::pin(async { ["c", "rust", "zig"].map(String::from).to_vec() })
    }));

    s.save(&me, "x/p/c", "mine", 0).await.unwrap();
    let o = s.overview(&me).await.unwrap();
    assert_eq!((o.courses.len(), o.latest), (1, "x"), "nobody checks asm");
    assert_eq!(o.languages["x"], ["rust", "c"]);
    assert_eq!(o.states["x/p"], State::Started);
    s.solved(&me, "x/p/rust").await.unwrap();
    let o = s.overview(&me).await.unwrap();
    assert_eq!(o.states["x/p"], State::Solved);
    assert!(o.proceed.is_empty());

    let (e, _) = s.open(&me, "x/p/c").await.unwrap();
    assert_eq!(e.problem.as_ref().unwrap().languages, ["rust", "c"]);
    assert_eq!(s.solved_in(&me, "x/p/c").await.unwrap(), ["rust"]);
    s.solved(&me, "x/p/go").await.unwrap();
    let solved = s.solved_in(&me, "x/p/c").await.unwrap();
    assert_eq!(solved, ["rust", "go"], "also if nobody checks it now");
    assert!(s.solution(&me, "x/p/c").await.is_err());
    let (source, why) = s.solution(&me, "x/p/rust").await.unwrap();
    assert_eq!((source.as_str(), why.as_str()), ("solution", "why"));
}

/// The hooks: who may tick, and who hears of a first completion.
#[tokio::test]
async fn lessons_and_tasks() {
    let lesson = Exercise {
        lesson: Some(DesignLesson {
            checks: vec![Check {
                id: "a".into(),
                ..Check::default()
            }],
            ..DesignLesson::default()
        }),
        ..ex("d/lesson")
    };
    let task = Exercise {
        task: Some(DesignTask::default()),
        ..ex("d/task")
    };
    let shelf = Shelf::new(vec![course("d", vec![lesson, task])]);
    let me = me();
    let mut s = service(&shelf, ticking());
    let heard: Arc<Mutex<Vec<String>>> = Arc::default();
    let hears = heard.clone();
    s.completed = Some(Arc::new(move |_, id| {
        hears.lock().unwrap().push(id);
        Box::pin(async {})
    }));
    s.can_review = Some(Arc::new(|_| Box::pin(async { Ok(true) })));

    let none = HashMap::new();
    let no = s.complete_lesson(&me, "d/task", &none).await.unwrap_err();
    assert_eq!(no.to_string(), r#""d/task" is not a lesson"#);
    let no = s.complete_lesson(&me, "d/lesson", &none).await.unwrap_err();
    assert!(no.is(Kind::Invalid));
    let right = HashMap::from([("a".to_owned(), Answer::default())]);
    shelf.is().overtake = 1;
    for _ in 0..2 {
        let w = s.complete_lesson(&me, "d/lesson", &right).await.unwrap();
        assert_eq!(w.state(), State::Solved);
    }

    let no = s.tick_design(&me, "d/task").await.unwrap_err();
    assert!(no.is(Kind::Precondition));
    assert!(s.design_example(&me, "d/task", "").await.is_err());
    // The tutor reviews nothing of a guest.
    s.tick_design(&guest(), "d/task").await.unwrap();
    let no = s.tick_design(&guest(), "d/lesson").await.unwrap_err();
    assert_eq!(no.to_string(), r#""d/lesson" is not a design task"#);
    s.design_example(&me, "d/task", "").await.unwrap();
    // It was done while the tutor was away, and the page sends the tick once more.
    s.tick_design(&me, "d/task").await.unwrap();
    assert_eq!(*heard.lock().unwrap(), ["d/lesson", "d/task"]);
}

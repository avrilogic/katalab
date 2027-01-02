//! Time stands still in these tests until everybody waits for it.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::task::JoinSet;
use tokio::time::{Instant, sleep, timeout};

use super::*;
use crate::kernel::{Time, async_trait, fault};
use crate::run::{Case, Json, Outlook, Param, Problem, Status, Step};

struct All;

impl Catalogue for All {
    fn exercise(&self, id: &str) -> Option<Exercise> {
        let one = Exercise {
            id: id.into(),
            ..Exercise::default()
        };
        match id {
            "none" => None,
            "problem" => Some(Exercise {
                problem: Some(Arc::new(problem())),
                ..one
            }),
            _ => Some(one),
        }
    }
}

/// An example and another case, both with the result 1.
fn problem() -> Problem {
    let case = |example| Case {
        args: vec![Json::Null],
        expected: Json::Number("1".into()),
        example,
        ..Case::default()
    };
    Problem {
        params: vec![Param::default()],
        cases: vec![case(true), case(false)],
        ..Problem::default()
    }
}

/// A runner whose jobs take a second. The real one is tested through the contract.
#[derive(Default)]
struct Timed {
    capacity: usize,
    down: AtomicBool,
    active: AtomicUsize,
    most: AtomicUsize,
    done: AtomicUsize,
    stopped: AtomicUsize,
    /// What a program prints.
    output: String,
}

fn timed(capacity: usize) -> Arc<Timed> {
    Arc::new(Timed {
        capacity,
        ..Timed::default()
    })
}

/// A job on a runner; whoever drops it before it is done has stopped it.
struct Busy<'a>(&'a Timed, bool);

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.active.fetch_sub(1, SeqCst);
        if !self.1 {
            self.0.stopped.fetch_add(1, SeqCst);
        }
    }
}

#[async_trait]
impl Runner for Timed {
    async fn status(&self) -> Result<Status> {
        if self.down.load(SeqCst) {
            return Err(fault("down"));
        }
        Ok(Status {
            ready: true,
            capacity: self.capacity,
            languages: vec![],
        })
    }

    async fn check(&self, _: &Job) -> Result<Outcome> {
        let active = self.active.fetch_add(1, SeqCst) + 1;
        self.most.fetch_max(active, SeqCst);
        let mut busy = Busy(self, false);
        sleep(Duration::from_secs(1)).await;
        busy.1 = true;
        if self.down.load(SeqCst) {
            return Err(fault("connection reset"));
        }
        self.done.fetch_add(1, SeqCst);
        Ok(Outcome {
            verdict: SOLVED.into(),
            steps: vec![Step {
                kind: "run".into(),
                output: self.output.clone(),
                ..Step::default()
            }],
            ..Outcome::default()
        })
    }
}

/// Remembers the finished runs and what was solved.
#[derive(Default)]
struct Book(Mutex<Vec<(String, bool)>>);

#[async_trait]
impl Recorder for Book {
    async fn ran(&self, _: &Actor, exercise: &str, solved: bool, _: &str) -> Result<()> {
        self.0.lock().unwrap().push((exercise.to_owned(), solved));
        Ok(())
    }
}

fn clock() -> Clock {
    let (noon, start) = (Time::from_unix_timestamp(1_797_163_200), Instant::now());
    let noon = noon.unwrap();
    Arc::new(move || noon + start.elapsed())
}

fn service(runners: &[&Arc<Timed>]) -> (Arc<Service>, Arc<Book>) {
    let book = Arc::new(Book::default());
    let runners = runners.iter().map(|r| (*r).clone() as Arc<dyn Runner>);
    let s = Service::new(Arc::new(All), book.clone(), runners.collect(), clock());
    (Arc::new(s), book)
}

fn someone() -> Actor {
    Actor {
        id: Uuid::new_v4(),
        ..Actor::default()
    }
}

async fn check(s: &Service, me: &Actor, exercise: &str, source: &str) -> Result<Outcome> {
    let quiet = |_| Ok(());
    s.check(me, "", exercise, source, "", false, &quiet).await
}

/// Lets everybody go on until they wait for time.
async fn settle() {
    sleep(Duration::from_millis(1)).await;
}

#[tokio::test(start_paused = true)]
async fn everybody_gets_an_answer() {
    let (a, b) = (timed(2), timed(1));
    let (s, _) = service(&[&a, &b]);
    let mut all = JoinSet::new();
    for _ in 0..20 {
        let s = s.clone();
        all.spawn(async move {
            let seen = Mutex::new(Vec::new());
            let tell = |o: Outlook| {
                seen.lock().unwrap().push(o);
                Ok(())
            };
            let res = s.check(&someone(), "", "x", "x", "", false, &tell).await;
            assert_eq!(res.unwrap().verdict, SOLVED);
            let seen = seen.into_inner().unwrap();
            assert_eq!(seen.last(), Some(&Outlook::default()));
            let falls = seen.is_sorted_by(|x, y| x.position >= y.position);
            assert!(falls, "{seen:?}");
        });
    }
    all.join_all().await;
    assert_eq!((a.most.load(SeqCst), b.most.load(SeqCst)), (2, 1));
    assert_eq!(a.done.load(SeqCst) + b.done.load(SeqCst), 20);
    assert!(s.hall.is_empty(), "something is left in the line");
}

#[tokio::test(start_paused = true)]
async fn a_newer_run_replaces() {
    let r = timed(1);
    let ((s, book), me) = (service(&[&r]), someone());
    let old = tokio::spawn({
        let (s, me) = (s.clone(), me.clone());
        async move { check(&s, &me, "x", "x").await }
    });
    settle().await;
    check(&s, &me, "x", "y").await.unwrap();
    let old = old.await.unwrap().unwrap_err();
    assert!(old.is(Kind::Conflict));
    assert_eq!(old.to_string(), "a newer run has replaced this one");
    assert_eq!(r.stopped.load(SeqCst), 1);
    // A replaced run is no run.
    assert_eq!(*book.0.lock().unwrap(), [("x".to_owned(), true)]);
}

#[tokio::test(start_paused = true)]
async fn a_runner_is_lost() {
    let (a, b) = (timed(1), timed(1));
    let (s, _) = service(&[&a, &b]);
    let start = |n: usize| {
        let mut all = JoinSet::new();
        for _ in 0..n {
            let s = s.clone();
            all.spawn(async move { check(&s, &someone(), "x", "x").await });
        }
        all
    };
    let unavailable = |r: &Result<Outcome>| matches!(r, Err(e) if e.is(Kind::Unavailable));
    let all = start(6);
    settle().await;
    a.down.store(true, SeqCst);
    let all = all.join_all().await;
    let lost = all.iter().filter(|r| unavailable(r)).count();
    assert_eq!((lost, all.iter().filter(|r| r.is_ok()).count()), (1, 5));
    assert_eq!(b.done.load(SeqCst), 5);

    // Both down: who waits is told, and who comes is refused.
    sleep(Duration::from_secs(60)).await;
    let all = start(3);
    settle().await;
    b.down.store(true, SeqCst);
    assert!(all.join_all().await.iter().all(unavailable));
    a.down.store(false, SeqCst);
    check(&s, &someone(), "x", "x").await.unwrap(); // a runner is back
}

#[tokio::test(start_paused = true)]
async fn a_caller_leaves() {
    let r = timed(1);
    let (s, book) = service(&[&r]);
    // The first one runs, the second one waits.
    let leave = async |after| {
        let after = Duration::from_millis(after);
        let me = someone();
        assert!(timeout(after, check(&s, &me, "x", "x")).await.is_err());
    };
    tokio::join!(leave(100), async {
        settle().await;
        leave(50).await;
    });
    assert!(s.hall.is_empty());
    assert_eq!((r.active.load(SeqCst), r.stopped.load(SeqCst)), (0, 1));
    assert!(book.0.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn refusals() {
    let (s, _) = service(&[&timed(1)]);
    let large = "x".repeat(MAX_SOURCE + 1);
    for (exercise, source, kind) in [
        ("none", "x", Kind::NotFound),
        ("x", " ", Kind::Invalid),
        ("x", large.as_str(), Kind::Invalid),
        ("x", "x\0", Kind::Invalid),
    ] {
        let e = check(&s, &someone(), exercise, source).await.unwrap_err();
        assert!(e.is(kind), "{e}");
    }
    let (s, _) = service(&[]);
    let e = check(&s, &someone(), "x", "x").await.unwrap_err();
    assert!(e.is(Kind::Unavailable), "no runner at all: {e}");
}

/// With members and guests mixed the estimate has to be right, as every run here takes a
/// second (SC-004).
#[tokio::test(start_paused = true)]
async fn an_estimate() {
    let (s, _) = service(&[&timed(3)]);
    for _ in 0..3 {
        // Learns how long it takes.
        check(&s, &someone(), "x", "x").await.unwrap();
    }
    let mut all = JoinSet::new();
    for i in 0..30 {
        sleep(Duration::from_millis(1)).await;
        let s = s.clone();
        let who = Actor {
            guest: i % 2 == 0,
            ..someone()
        };
        all.spawn(async move {
            let last = Mutex::new(Outlook::default());
            let tell = |o: Outlook| {
                let last = std::mem::replace(&mut *last.lock().unwrap(), o);
                // The last word before the start, a second ago at most.
                let left = last.starts_in;
                assert!(o.position > 0 || left.whole_seconds() <= 1, "{left}");
                Ok(())
            };
            let res = s.check(&who, "", "x", "x", "", false, &tell).await;
            res.unwrap();
        });
    }
    all.join_all().await;
}

/// Writes nothing but what it was asked for.
struct Plain;

impl Harness for Plain {
    fn compose(
        &self,
        language: &str,
        source: &str,
        _: &Problem,
        cases: &[usize],
        marker: &str,
    ) -> Result<(String, BTreeMap<String, String>)> {
        assert_eq!(marker, "KATALAB-7");
        Ok((format!("{language}{source}{cases:?}"), BTreeMap::new()))
    }
}

#[tokio::test(start_paused = true)]
async fn a_problem() {
    let r = Arc::new(Timed {
        capacity: 1,
        output: "KATALAB-7[0,1,0]".into(),
        ..Timed::default()
    });
    let (s, book) = service(&[&r]);
    let e = check(&s, &someone(), "problem", "x").await.unwrap_err();
    assert!(e.is(Kind::Unavailable), "{e}");
    let mut s = Arc::into_inner(s).unwrap();
    s.harness = Some(Arc::new(Plain));
    s.nonce = Some(Arc::new(|| "7".to_owned()));
    // The examples pass, and that is noted nowhere.
    let res = check(&s, &someone(), "problem", "x").await.unwrap();
    assert_eq!((res.verdict.as_str(), res.total), (SOLVED, 1));
    assert!(book.0.lock().unwrap().is_empty());
    let me = someone();
    let all = s.check(&me, "", "problem", "x", "", true, &|_| Ok(()));
    let res = all.await.unwrap();
    assert_eq!((res.verdict.as_str(), res.total), ("wrong_answer", 2));
    let noted = [("problem".to_owned(), false)];
    assert_eq!(*book.0.lock().unwrap(), noted);
    let passes = s.passes(&me, "", "problem", "x").await;
    assert!(!passes.unwrap());
}

use std::sync::LazyLock;

use super::*;
use Kind::{Hint, RunFailed, RunPassed, TooEasy, Tutor};

static CONCEPTS: LazyLock<Vec<Concept>> = LazyLock::new(|| {
    concepts(&[
        ("ownership", "Ownership", "memory"),
        ("lifetimes", "Lifetimes", "memory"),
        ("threads", "Threads", "concurrency"),
        ("testing", "Testing", "errors"),
    ])
});

static TAGS: LazyLock<BTreeMap<String, Vec<Tag>>> = LazyLock::new(|| {
    tags(&[
        ("r/threads1", &["threads", "ownership"]),
        ("r/tests1", &["testing"]),
        ("r/move1", &["ownership"]),
        ("r/move2", &["ownership"]),
        ("r/move3", &["ownership"]),
        ("r/move4", &["ownership"]),
        ("r/move5", &["ownership"]),
        ("r/life1", &["lifetimes"]),
        ("r/life2", &["lifetimes"]),
        ("r/life3", &["lifetimes"]),
    ])
});

fn tagged(h: &History) -> Facts<'_> {
    Facts {
        tags: &TAGS,
        concepts: &CONCEPTS,
        ..facts(&h.actions)
    }
}

/// The independent test of story 2: five ownership exercises at the first try, three lifetime
/// exercises failed several times.
#[test]
fn story_two() {
    let mut h = History::new(start());
    for e in ["r/move1", "r/move2", "r/move3", "r/move4", "r/move5"] {
        h = h.add(e, &[RunPassed]);
    }
    for e in ["r/life1", "r/life2", "r/life3"] {
        h = h.add(e, &[RunFailed; 4]);
    }
    let now = h.at + Duration::HOUR;
    let levels = map(&tagged(&h), now);
    let (own, life) = (find(&levels, "ownership"), find(&levels, "lifetimes"));
    assert_eq!((own.step, own.certainty), (Step::Mastered, Certainty::High));
    assert!(says(own, "Solved 5 of 5 at the first try."), "{own:?}");
    assert_eq!((life.step, life.value), (Step::Learning, 0.0));
    let why = "Not solved yet: 3 exercises, after 12 failed runs.";
    assert!(says(life, why), "{life:?}");
    assert_eq!(life.last_practice, Some(h.at));
    assert_eq!(gains(&levels, &CONCEPTS, &importance(&[])), ["lifetimes"]);
    // The same facts give the same map.
    assert_eq!(levels, map(&tagged(&h), now));
    // An untouched concept is not on the map.
    assert!(levels.iter().all(|l| l.concept != "threads"));
}

#[test]
fn attempts_hints_tutor() {
    let h = History::new(start())
        .add("r/move1", &[RunFailed, RunPassed])
        .add("r/move2", &[Hint, Tutor, Tutor, RunPassed])
        .add("r/move3", &[RunFailed; 7])
        .add("r/move3", &[RunPassed]);
    let levels = map(&tagged(&h), h.at);
    let l = find(&levels, "ownership");
    // 0.85, 1 − 0.15 − 0.2 = 0.65, 0.3
    assert!(near(l.value, (0.85 + 0.65 + 0.3) / 3.0), "{l:?}");
    assert_eq!((l.step, l.certainty), (Step::Solid, Certainty::High));
    for r in [
        "Solved 1 of 3 at the first try.",
        "Needed three runs or more on 1 exercise.",
        "Opened the hint on 1 exercise.",
        "Asked the tutor twice before solving.",
    ] {
        assert!(says(l, r), "no {r:?} in {:?}", l.reasons);
    }
}

#[test]
fn runs_after_solving_do_not_count() {
    let after = [RunPassed, RunFailed, RunFailed, Hint, Tutor];
    let h = History::new(start()).add("r/tests1", &after);
    let levels = map(&tagged(&h), h.at);
    let l = find(&levels, "testing");
    assert_eq!((l.value, l.step), (1.0, Step::Solid));
    assert!(says(l, "Only one exercise so far"), "{l:?}");
}

#[test]
fn side_tags_weigh_half() {
    let h = History::new(start()).add("r/threads1", &[RunPassed]);
    let levels = map(&tagged(&h), h.at);
    let l = find(&levels, "ownership");
    let got = (l.certainty, l.value, l.step);
    assert_eq!(got, (Certainty::Low, 1.0, Step::Solid));
}

#[test]
fn solved_before_counting() {
    let solved = [("r/move1", 0), ("r/move2", 0), ("r/move3", 1)];
    let solved = solved.map(|(e, hours)| (e.to_owned(), start() + Duration::hours(hours)));
    // move3 was solved by a recorded run: that run counts, not the work.
    let h = History::new(start() + Duration::minutes(58)).add("r/move3", &[RunFailed, RunPassed]);
    let f = Facts {
        solved: &solved.into(),
        ..tagged(&h)
    };
    let levels = map(&f, start() + Duration::hours(2));
    let l = find(&levels, "ownership");
    assert!(
        says(l, "Solved 2 before KataLab counted attempts."),
        "{l:?}"
    );
    assert!(says(l, "Solved 0 of 1 at the first try."), "{l:?}");
    assert!(near(l.value, (0.7 * 0.5 * 2.0 + 0.85) / 2.0), "{l:?}");
}

#[test]
fn fading() {
    let mut h = History::new(start());
    for e in ["r/move1", "r/move2", "r/move3", "r/move4"] {
        h = h.add(e, &[RunPassed]);
    }
    let after = |days: i64| {
        let levels = map(&tagged(&h), h.at + Duration::days(days));
        find(&levels, "ownership").clone()
    };
    let l = after(20);
    assert!(!l.fading && l.value == 1.0, "{l:?}");
    let l = after(51);
    assert!(l.fading && near(l.value, 0.8), "{l:?}");
    assert_eq!(l.step, Step::Solid);
    assert!(
        says(&l, "Last practice 51 days ago: it is fading."),
        "{l:?}"
    );
    let l = after(400);
    assert!(near(l.value, 0.6), "{l:?}");
}

#[test]
fn starting_again() {
    let h = History::new(start())
        .add("r/life1", &[RunFailed; 3])
        .add("r/threads1", &[RunFailed; 3])
        .add("r/move1", &[RunPassed])
        .reset("lifetimes");
    let solved = [("r/move1".to_owned(), h.at)].into();
    let on_map = |h: &History, now: Time| {
        let f = Facts {
            solved: &solved,
            ..tagged(h)
        };
        map(&f, now)
    };
    let levels = on_map(&h, h.at);
    assert!(
        levels.iter().all(|l| l.concept != "lifetimes"),
        "{levels:?}"
    );
    let own = find(&levels, "ownership");
    assert!(near(own.value, 1.0 / 1.5), "{own:?}");

    let h = h.add("r/life2", &[RunPassed]);
    let levels = on_map(&h, h.at + Duration::hours(48));
    let l = find(&levels, "lifetimes");
    assert!(
        l.value == 1.0 && says(l, "Started again 2 days ago."),
        "{l:?}"
    );

    let h = h.reset("");
    assert_eq!(on_map(&h, h.at), []);
}

#[test]
fn only_opened() {
    let h = History::new(start()).add("r/tests1", &[Hint]);
    let levels = map(&tagged(&h), h.at);
    let l = find(&levels, "testing");
    assert_eq!(l.step, Step::New);
    assert!(says(l, "Opened, but not run yet."), "{l:?}");
}

#[test]
fn where_to_gain_most() {
    let level = |(concept, value): (&str, f64)| Level {
        concept: concept.into(),
        step: Step::Learning,
        certainty: Certainty::Low,
        value,
        last_practice: None,
        fading: false,
        reasons: Vec::new(),
    };
    let levels = [
        ("ownership", 0.1),
        ("lifetimes", 0.3),
        ("threads", 0.2),
        ("testing", 0.0),
    ];
    let levels = levels.map(level);
    let middle = gains(&levels, &CONCEPTS, &importance(&[]));
    assert_eq!(middle, ["testing", "ownership", "threads"]);
    let some = importance(&[("concurrency", 4), ("errors", 0)]);
    let some = gains(&levels, &CONCEPTS, &some);
    assert_eq!(some, ["threads", "ownership", "lifetimes"]);
    let enough = [level(("ownership", 0.9))];
    assert!(gains(&enough, &CONCEPTS, &importance(&[])).is_empty());
}

#[test]
fn too_easy_counts() {
    let h = History::new(start())
        .add("r/life1", &[RunFailed])
        .add("r/life2", &[TooEasy]);
    let f = Facts {
        concepts: &NAMED,
        ..tagged(&h)
    };
    let levels = map(&f, h.at);
    let l = find(&levels, "lifetimes");
    assert!(near(l.value, 1.0 / (1.0 + 1.0 / 3.0)), "{l:?}");
    assert!(says(l, "Said 1 exercise was too easy."), "{l:?}");
}

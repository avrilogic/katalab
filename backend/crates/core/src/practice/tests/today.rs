use super::*;
use crate::kernel;
use Kind::{RunFailed, RunPassed};

fn entry(kind: EntryKind, target: &str, minutes: i32, state: State) -> Entry {
    Entry {
        kind,
        target: target.into(),
        why: Why::Path,
        reason: "The next step in Rustlings.".into(),
        concepts: Vec::new(),
        minutes,
        state,
        counts_for: String::new(),
    }
}

/// Story 4, scenario 6: nothing known yet.
#[test]
fn a_start_with_nothing_known() {
    let mut c = choice(Language::Rust);
    let list = pick(&candidates(&c), 20, &[]);
    let want = ["r/var1", "ownership", "r/var2", "r/move1"];
    assert_eq!(targets(&list), want);
    assert_eq!(list[0].why, Why::Start);
    assert_eq!(list[0].reason, "A good place to start in Rustlings.");
    assert_eq!(list[1].kind, EntryKind::Explainer);
    // Both languages take turns.
    c.profile.language = Language::Both;
    let list = pick(&candidates(&c), 10, &[]);
    assert_eq!(targets(&list), ["r/var1", "c/decl", "ownership"]);
}

/// Story 4, scenario 1: path, gap, explainer, stretch, each with its reason.
#[test]
fn with_a_history() {
    let solved = ["r/var1", "r/var2", "r/move1", "r/move2"];
    let mut h = History::new(start());
    for e in solved {
        h = h.add(e, &[RunPassed]);
    }
    h = h.add("r/life1", &[RunFailed; 4]);
    let tag = |(i, k): (usize, &String)| Tag {
        concept: k.clone(),
        main: i == 0,
    };
    let of = |e: &Exercise| e.concepts.iter().enumerate().map(tag).collect();
    let f = Facts {
        tags: &SHELF.iter().map(|e| (e.id.clone(), of(e))).collect(),
        concepts: &NAMED,
        ..facts(&h.actions)
    };
    let mut c = Choice {
        solved: set(&solved),
        levels: map(&f, h.at),
        ..choice(Language::Rust)
    };
    let all = candidates(&c);
    let first = |why: Why| all.iter().find(|e| e.why == why).unwrap();
    let e = first(Why::Path);
    assert_eq!((e.target.as_str(), e.minutes), ("r/quiz1", QUIZ_MINUTES));
    assert_eq!(e.reason, "The next step in Rustlings.");
    let e = first(Why::Gap);
    assert_eq!(e.target, "r/life1");
    let why = "Lifetimes is where you can gain most. \
               Not solved yet: 1 exercise, after 4 failed runs.";
    assert!(e.reason.starts_with(why), "{e:?}");
    let e = first(Why::Explain);
    assert_eq!(e.target, "lifetimes");
    let why = "Lifetimes is still weak; this page shows it step by step.";
    assert_eq!(e.reason, why);
    let e = first(Why::Stretch);
    assert_eq!(e.target, "r/move3");
    assert!(e.reason.contains("solid in ownership"), "{e:?}");
    for m in MINUTES {
        let list = pick(&all, m, &[]);
        let sum: i32 = list.iter().map(|e| e.minutes).sum();
        assert!((3..=6).contains(&list.len()), "{m} minutes: {list:?}");
        assert!(sum <= m + QUIZ_MINUTES, "{m} minutes: {sum}");
    }
    let list = pick(&all, 20, &[]);
    assert_eq!(targets(&list), ["r/quiz1", "r/life1", "lifetimes"]);

    // Story 3, scenario 2: an area that does not matter at all is left out.
    c.profile.importance = importance(&[("memory", 0)]);
    for e in candidates(&c) {
        let k = NAMED.iter().find(|k| k.id == e.concepts[0]).unwrap();
        assert_ne!(k.area, "memory", "{e:?}");
    }
    // And one that matters very much comes first among the gaps.
    c.profile.importance = importance(&[("concurrency", VERY)]);
    c.levels.push(Level {
        concept: "threads".into(),
        step: Step::Learning,
        certainty: Certainty::Low,
        value: 0.1,
        last_practice: None,
        fading: false,
        reasons: Vec::new(),
    });
    let all = candidates(&c);
    let gap = all.iter().find(|e| e.why == Why::Gap).unwrap();
    assert_eq!(gap.target, "r/threads1");
}

#[test]
fn next_and_pick() {
    let open =
        |target: &str, minutes: i32| entry(EntryKind::Exercise, target, minutes, State::Open);
    let all = [open("a", 4), open("b", 4), open("c", 10), open("d", 4)];
    assert_eq!(next(&all, &all[..2]).unwrap().target, "c");
    assert!(next(&all, &all).is_none());
    // What is done counts for the time; what was taken off does not.
    let have = [
        entry(EntryKind::Exercise, "a", 4, State::Done),
        entry(EntryKind::Exercise, "x", 4, State::NotNow),
    ];
    assert_eq!(targets(&pick(&all, 10, &have)), ["b", "c"]);
}

#[test]
fn a_day() {
    let open = |kind: EntryKind, target: &str| entry(kind, target, 4, State::Open);
    let mut d = Day::restore(DayData {
        day: "2026-12-17".into(),
        entries: vec![
            open(EntryKind::Exercise, "r/var1"),
            open(EntryKind::Explainer, "lifetimes"),
            open(EntryKind::Exercise, "r/life1"),
            open(EntryKind::Exercise, "r/move1"),
        ],
        profile_version: 1,
        note: String::new(),
        version: 3,
        made_at: None,
    });
    for (i, to, version, want) in [
        (0, State::NotNow, 2, kernel::Kind::Conflict),
        // An exercise is not done by hand, and an explainer never too easy.
        (0, State::Done, 3, kernel::Kind::Precondition),
        (1, State::Easy, 3, kernel::Kind::Precondition),
        (9, State::NotNow, 3, kernel::Kind::NotFound),
        (-1, State::NotNow, 3, kernel::Kind::NotFound),
        (0, State::Open, 3, kernel::Kind::Invalid),
    ] {
        let no = d.change(i, Some(to), version).unwrap_err();
        assert!(no.is(want), "{i} {to:?}: {no}");
    }
    let no = d.change(0, None, 3).unwrap_err().to_string();
    assert_eq!(no, r#"an entry cannot become """#);
    for (i, s) in [State::NotNow, State::Done, State::Easy]
        .into_iter()
        .enumerate()
    {
        d.change(i as i32, Some(s), 3).unwrap();
    }
    let twice = d.change(0, Some(State::NotNow), 3).unwrap_err();
    assert!(twice.is(kernel::Kind::Precondition));
    assert!(!d.finished() && d.changed());
    d.tick(&set(&["r/move1", "r/var1"]), &[]);
    let states = d.data().entries.iter().map(|e| e.state);
    let want = [State::NotNow, State::Done, State::Easy, State::Done];
    assert!(states.eq(want) && d.finished(), "{d:?}");

    // Saved: the next version; the list then waits for no write.
    let mut s = d.saved();
    assert!(s.data().version == 4 && !s.changed());
    s.add(open(EntryKind::Exercise, "r/var2"), 4).unwrap();
    let e = &s.data().entries[4];
    assert_eq!(e.why, Why::More);
    assert_eq!(e.reason, "One more: the next step in Rustlings.");
    assert!(!s.finished());

    // A new profile: open entries are chosen again, the others stay.
    assert!(s.stale(2) && !s.stale(1));
    s.refresh(vec![open(EntryKind::Exercise, "r/threads1")], 2);
    let want = ["r/var1", "lifetimes", "r/life1", "r/move1", "r/threads1"];
    assert_eq!(targets(&s.data().entries), want);
    assert_ne!(s.data().note, "");
}

#[test]
fn a_profile() {
    let areas = strings(&["memory", "concurrency"]);
    let p = Profile::fresh();
    assert!(!p.saved() && p.of("memory") == MIDDLE && p.check(&areas).is_ok());
    let rust = profile(Language::Rust);
    let of = |list: &[(&str, i32)]| Profile {
        importance: importance(list),
        ..rust.clone()
    };
    let half_an_hour = Profile {
        minutes: 30,
        ..rust.clone()
    };
    for (bad, why) in [
        (
            of(&[("memory", 5)]),
            "the importance of \"memory\" must be from 0 to 4",
        ),
        (of(&[("cooking", 1)]), "there is no area \"cooking\""),
        (half_an_hour, "a day has 10, 20 or 40 minutes here, not 30"),
        (
            profile(Language::parse("go")),
            "the language is rust, c or both, not \"go\"",
        ),
    ] {
        let no = bad.check(&areas).unwrap_err();
        assert!(no.is(kernel::Kind::Invalid));
        assert_eq!(no.to_string(), why);
    }
}

#[test]
fn what_is_today_somewhere() {
    let now = december(17, 23, 30);
    for (day, ok) in [
        ("2026-12-17", true),
        ("2026-12-18", true),
        ("2026-12-16", true),
        ("2026-12-19", false),
        ("2026-12-15", false),
        ("17.12.2026", false),
        ("+026-12-17", false),
        ("2026-12-171", false),
        ("2026-02-30", false),
    ] {
        assert_eq!(check_day(day, now).is_ok(), ok, "{day}");
    }
}

#[test]
fn the_key_of_a_profile() {
    let a = Profile::fresh();
    let mut b = Profile::fresh();
    (b.streak, b.version) = (false, 9);
    assert_eq!(a.key(), b.key());
    b.importance = importance(&[("memory", 0)]);
    assert!(a.key() != b.key() && a.key() >= 0);
}

/// Problems and system design are in no language of the profile: they fit every one, take
/// their own minutes and are not brought back for reviews.
#[test]
fn entries_in_any_language() {
    let mut named = NAMED.clone();
    named.extend(concepts(&[("graphs", "Graphs", "algorithms")]));
    let mut shelf = SHELF.clone();
    shelf.push(Exercise {
        id: "algorithms/maze".into(),
        course: "algorithms".into(),
        course_name: "Algorithms".into(),
        minutes: 15,
        no_review: true,
        concepts: strings(&["graphs"]),
        ..Default::default()
    });
    let mut c = Choice {
        concepts: &named,
        exercises: &shelf,
        ..choice(Language::C)
    };
    let list = candidates(&c);
    let maze = list.iter().find(|e| e.target == "algorithms/maze").unwrap();
    assert_eq!(maze.minutes, 15);
    assert_eq!(maze.reason, "A good place to start in Algorithms.");
    // The chosen language comes first; any language only after it, unless nothing else
    // matters.
    assert_eq!(list[0].target, "c/decl");
    c.profile.importance = importance(&[
        ("basics", 0),
        ("memory", 0),
        ("concurrency", 0),
        ("algorithms", VERY),
    ]);
    let list = pick(&candidates(&c), 20, &[]);
    assert_eq!(list[0].target, "algorithms/maze");
    c.profile = profile(Language::C);
    // Solved long ago: no review for it.
    let h = History::new(start()).add("algorithms/maze", &[RunPassed]);
    let f = Facts {
        solved: &[("algorithms/maze".to_owned(), start())].into(),
        tags: &tags(&[("algorithms/maze", &["graphs"])]),
        concepts: &named,
        ..facts(&h.actions)
    };
    c.solved = set(&["algorithms/maze"]);
    c.reviews = reviews(&f);
    c.now = start() + 62 * DAY;
    assert!(candidates(&c).iter().all(|e| e.why != Why::Again));
}

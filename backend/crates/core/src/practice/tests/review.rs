use super::*;
use Kind::{RunFailed, RunPassed};

/// The independent test of story 5.
#[test]
fn the_schedule() {
    let mut h = History::new(start())
        .add("r/life1", &[RunFailed; 5])
        .add("r/life1", &[RunPassed])
        .add("r/move1", &[RunPassed]);
    let (solved_life, solved_move) = (h.actions[5].at, h.at);
    let r = reviews(&facts(&h.actions));
    // After five failed runs: due after a day, so it is there two days later.
    let life = &r["r/life1"];
    assert_eq!((life.step, life.due), (1, solved_life + DAY));
    // At once: about a week.
    let moved = &r["r/move1"];
    assert_eq!((moved.step, moved.due), (3, solved_move + 7 * DAY));
    let after_two = due(&r, solved_move + 2 * DAY);
    assert_eq!(after_two, [life]);

    // Passed at the first run: about two to three weeks; then it fails: from the start.
    let first = solved_move + 7 * DAY;
    h.review("r/move1", "r/move1", first, true);
    // A second run of the same review counts no more.
    h.review("r/move1", "r/move1", first + Duration::MINUTE, false);
    let r = &reviews(&facts(&h.actions))["r/move1"];
    assert_eq!((r.step, r.due), (4, first + 16 * DAY));
    assert_eq!((r.passed, r.failed), (1, 0));
    let failed = first + 16 * DAY;
    h.review("r/move2", "r/move1", failed, false);
    let r = &reviews(&facts(&h.actions))["r/move1"];
    assert_eq!((r.step, r.due, r.failed), (1, failed + DAY, 1));

    // A review long before it is due does not count.
    let mut early = History::new(start()).add("r/var1", &[RunPassed]);
    early.review("r/var1", "r/var1", early.at + 2 * DAY, true);
    let r = &reviews(&facts(&early.actions))["r/var1"];
    assert_eq!((r.passed, r.step), (0, 3));
    // Solved before attempts were counted: a week; other intervals from the admin.
    let f = Facts {
        solved: &[("r/var2".to_owned(), start())].into(),
        intervals: &[2, 4, 8, 30],
        ..facts(&[])
    };
    let r = &reviews(&f)["r/var2"];
    assert_eq!((r.step, r.due), (3, start() + 8 * DAY));
}

#[test]
fn they_count_for_the_level() {
    let mut h = History::new(start()).add("r/move1", &[RunPassed]);
    let at = h.at + 7 * DAY;
    h.review("r/move1", "r/move1", at, false);
    let f = Facts {
        tags: &tags(&[("r/move1", &["ownership"])]),
        concepts: &NAMED,
        ..facts(&h.actions)
    };
    let levels = map(&f, h.at + 8 * DAY);
    let l = find(&levels, "ownership");
    assert_eq!((l.value, l.last_practice), (0.5, Some(at)));
    assert!(says(l, "Passed 0 of 1 review."), "{l:?}");
}

/// Story 5, scenarios 3 and 4: a sibling instead, and at most half the time.
#[test]
fn in_todays_list() {
    let mut h = History::new(start());
    for e in ["r/move1", "r/move2", "r/var1", "r/var2"] {
        h = h.add(e, &[RunPassed]);
    }
    h.review("r/move1", "r/move1", h.at + 7 * DAY, true);
    let now = h.at + 30 * DAY;
    // move3 was solved yesterday: not due, never reviewed, a sibling of move1.
    h.put(now - DAY, "r/move3", RunPassed, "", "");
    let f = Facts {
        concepts: &NAMED,
        ..facts(&h.actions)
    };
    let solved = set(&["r/move1", "r/move2", "r/var1", "r/var2", "r/move3"]);
    let mut c = Choice {
        solved: solved.clone(),
        reviews: reviews(&f),
        levels: map(&f, now),
        now,
        ..choice(Language::Rust)
    };
    c.profile.importance = importance(&[("memory", VERY)]);
    let all = candidates(&c);
    let again: Vec<&Entry> = all.iter().filter(|e| e.why == Why::Again).collect();
    assert_eq!(again.len(), 4, "{again:?}");
    assert_eq!(again[0].concepts[0], "ownership");
    assert_eq!(all[0].why, Why::Again);
    // move1 was reviewed before: a sibling comes, move2 would be its own.
    let sibling = again.iter().find(|e| e.counts_for == "r/move1").unwrap();
    assert_eq!(sibling.target, "r/move3");
    let reason = &sibling.reason;
    assert!(reason.starts_with("Instead of move1"), "{reason}");
    let list = pick(&all, 20, &[]);
    let taken = list.iter().filter(|e| e.why == Why::Again);
    let sum: i32 = taken.map(|e| e.minutes).sum();
    assert!((1..=10).contains(&sum), "{sum} of 20 minutes");
    // A review entry is done once a review was made after the list.
    let (target, of) = (list[0].target.clone(), list[0].counts_for.clone());
    let mut d = Day::new("2026-12-17", list, 1, now);
    let mut after = History::new(now);
    after.review(&target, &of, now + Duration::HOUR, false);
    d.tick(&solved, &after.actions);
    let states = d.data().entries.iter().map(|e| e.state == State::Done);
    let done: Vec<usize> = states.enumerate().filter(|s| s.1).map(|s| s.0).collect();
    assert_eq!(done, [0]);
}

#[test]
fn intervals() {
    assert!(check_intervals(&DEFAULT_INTERVALS).is_ok());
    for bad in [&[1][..], &[3, 2], &[0, 4], &[1, 400], &[1, 1]] {
        let no = check_intervals(bad).unwrap_err();
        assert!(no.is(crate::kernel::Kind::Invalid), "{bad:?}: {no}");
    }
}

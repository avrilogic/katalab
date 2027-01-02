use super::*;

/// 2026-12-13, noon.
fn noon() -> Time {
    Time::from_unix_timestamp(1_797_163_200).unwrap()
}

fn seconds(n: i64) -> Duration {
    Duration::seconds(n)
}

fn line(capacity: &[usize]) -> Line {
    let mut l = Line::new(capacity.len());
    for (i, c) in capacity.iter().enumerate() {
        l.set_runner(i, true, *c);
    }
    l
}

fn member() -> Who {
    Who {
        id: Uuid::new_v4(),
        ..Who::default()
    }
}

fn guest() -> Who {
    Who {
        id: Uuid::new_v4(),
        guest: true,
        address: Uuid::new_v4().to_string(),
    }
}

fn enter(l: &mut Line, who: Who) -> Ticket {
    l.enter(who, seconds(2), noon()).unwrap().0
}

fn outlook(position: usize, starts_in: Duration) -> Outlook {
    Outlook {
        position,
        starts_in,
    }
}

fn is_exhausted(r: Result<(Ticket, Option<Ticket>)>) -> bool {
    r.is_err_and(|e| e.is(Kind::Exhausted))
}

#[test]
fn first_come_first_served() {
    let mut l = line(&[1]);
    let [a, b, c] = [(); 3].map(|()| enter(&mut l, member()));
    assert_eq!(l.next(noon()), [a]);
    let f = l.forecast(noon());
    assert_eq!(f[&b], outlook(1, seconds(2)));
    assert_eq!(f[&c], outlook(2, seconds(4)));
    assert!(!f.contains_key(&a));
    assert!(l.next(noon()).is_empty(), "more places than there are");
    l.leave(b); // gives up waiting
    l.leave(a);
    l.leave(a); // twice does not free a second place
    assert_eq!(l.next(noon()), [c]);
    enter(&mut l, member());
    assert!(l.next(noon()).is_empty(), "more places than there are");
}

#[test]
fn one_run_per_person() {
    for me in [member(), guest()] {
        let mut l = line(&[1]);
        let first = enter(&mut l, me.clone());
        l.next(noon());
        let (second, replaced) = l.enter(me.clone(), seconds(1), noon()).unwrap();
        // The running one is to be ended by its owner.
        assert_eq!(replaced, Some(first));
        assert_eq!(l.runner(first), Some(0));
        let (third, replaced) = l.enter(me.clone(), seconds(1), noon()).unwrap();
        assert_eq!((replaced, l.waiting()), (Some(second), 1));
        l.leave(first);
        l.leave(second);
        assert_eq!(l.next(noon()), [third]);
        assert_eq!(l.active[&me.id], third);
    }
}

#[test]
fn limits() {
    let all = [
        (member as fn() -> Who, MAX_PER_MINUTE, MAX_WAITING),
        (guest, MAX_PER_MINUTE_GUEST, MAX_GUESTS_WAITING),
    ];
    for (who, minute, waiting) in all {
        let (mut l, me) = (line(&[1]), who());
        for _ in 0..minute {
            let t = enter(&mut l, me.clone());
            l.leave(t);
        }
        let soon = l.enter(me.clone(), Duration::ZERO, noon() + seconds(59));
        assert!(is_exhausted(soon), "run {} in a minute", minute + 1);
        enter(&mut l, who()); // others are not affected
        let later = l.enter(me, Duration::ZERO, noon() + Duration::MINUTE);
        assert!(later.is_ok(), "a minute later");

        let mut l = line(&[1]);
        enter(&mut l, who());
        l.next(noon());
        let mut last = Who::default();
        for _ in 0..waiting {
            last = who();
            enter(&mut l, last.clone());
        }
        assert!(is_exhausted(l.enter(who(), Duration::ZERO, noon())));
        // Who already waits may send a newer one.
        enter(&mut l, last);
        assert_eq!(l.waiting(), waiting);
        if waiting == MAX_GUESTS_WAITING {
            enter(&mut l, member()); // a full line of guests is no concern of members
        }
    }

    // Many browsers behind one address.
    let mut l = line(&[1]);
    let behind = || Who {
        address: "same".into(),
        ..guest()
    };
    for _ in 0..MAX_PER_MINUTE_ADDRESS {
        let t = enter(&mut l, behind());
        l.leave(t);
    }
    assert!(is_exhausted(l.enter(behind(), Duration::ZERO, noon())));
}

#[test]
fn runners() {
    let none = Line::new(2).enter(member(), Duration::ZERO, noon());
    assert!(none.unwrap_err().is(Kind::Unavailable));
    let mut l = line(&[2, 2]);
    for _ in 0..5 {
        enter(&mut l, member());
    }
    let got = l.next(noon());
    assert_eq!(got.len(), 4);
    assert_eq!((l.runners[0].used, l.runners[1].used), (2, 2));
    assert_ne!(l.runner(got[0]), l.runner(got[1]), "not spread");
    // One is lost: nothing new goes there, also when its runs have ended.
    l.set_runner(0, false, 0);
    for t in got {
        if l.runner(t) == Some(0) {
            l.leave(t);
        }
    }
    assert!(l.next(noon()).is_empty(), "a lost runner got a run");
    l.set_runner(0, true, 2);
    assert_eq!(l.next(noon()).len(), 1, "it is back, but the line stands");
}

#[test]
fn forgets() {
    let mut l = line(&[1]);
    let t = enter(&mut l, guest());
    l.leave(t);
    let later = noon() + seconds(120);
    l.enter(member(), Duration::ZERO, later).unwrap();
    assert_eq!(l.recent.len(), 1);

    // Also of somebody who goes on and on.
    let (mut l, me) = (line(&[1]), guest());
    for i in 0..1000 {
        let t = l.enter(me.clone(), Duration::ZERO, noon() + seconds(10 * i));
        l.leave(t.unwrap().0);
    }
    let kept: Vec<usize> = l.recent.values().map(Vec::len).collect();
    assert_eq!(kept, [6, 6]);
}

#[test]
fn places_of_guests() {
    for (capacity, want) in [
        (0, 0),
        (1, 1),
        (2, 1),
        (3, 2),
        (4, 3),
        (5, 3),
        (8, 6),
        (16, 12),
    ] {
        assert_eq!(guest_places(capacity), want, "of {capacity}");
    }
}

/// Runs the line until it is empty and returns the order, "m" and "g".
fn play(l: &mut Line, mut tick: impl FnMut(&mut Line, usize)) -> String {
    let mut order = String::new();
    for step in 0..1000 {
        if l.waiting() + l.running.len() == 0 {
            break;
        }
        for t in l.next(noon()) {
            order.push(if l.is_guest(t) { 'g' } else { 'm' });
        }
        if let Some(first) = l.running.first().copied() {
            l.leave(first);
        }
        tick(l, step);
    }
    order
}

#[test]
fn members_before_guests() {
    let mut l = line(&[1]);
    for _ in 0..2 {
        enter(&mut l, guest());
    }
    for _ in 0..7 {
        enter(&mut l, member());
    }
    assert_eq!(play(&mut l, |_, _| {}), "mmmgmmmgm");

    // Members without a break: every guest gets through (SC-003).
    let mut l = line(&[1]);
    for _ in 0..5 {
        enter(&mut l, guest());
    }
    enter(&mut l, member());
    let order = play(&mut l, |l, step| {
        if step < 40 {
            enter(l, member());
        }
    });
    assert_eq!(order[..20], "mmmg".repeat(5));
}

#[test]
fn guests_leave_room() {
    let mut l = line(&[8]);
    for _ in 0..20 {
        enter(&mut l, guest());
    }
    assert_eq!(l.next(noon()).len(), 6);
    // Members find the other two at once, and that is no passing.
    enter(&mut l, member());
    enter(&mut l, member());
    assert_eq!((l.next(noon()).len(), l.passed), (2, 0));
}

/// The forecast must say what then happens, if every run takes as long as expected.
#[test]
fn a_forecast() {
    for capacity in [1, 2, 3, 8] {
        let mut l = line(&[capacity]);
        for i in 0..30 {
            let who = if i % 3 == 0 { member() } else { guest() };
            l.enter(who, seconds(1 + i % 4), noon()).unwrap();
        }
        l.next(noon());
        let said = l.forecast(noon());
        assert_eq!(said.len(), l.waiting());
        let mut place = 0;
        while l.waiting() > 0 {
            let ends = |t: &Ticket| (l.runs[t].at.unwrap().1 + l.runs[t].takes, *t);
            let ends = l.running.iter().map(ends);
            let (now, next) = ends.min_by_key(|(at, _)| *at).unwrap();
            l.leave(next);
            for t in l.next(now) {
                place += 1;
                assert_eq!(said[&t], outlook(place, now - noon()), "{t:?}");
            }
        }
    }
    // A run that takes longer than expected does not make it negative.
    let mut l = line(&[1]);
    enter(&mut l, member());
    l.next(noon());
    let t = enter(&mut l, member());
    let f = l.forecast(noon() + Duration::MINUTE);
    assert_eq!(f[&t].starts_in, Duration::ZERO);
}

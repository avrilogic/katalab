//! Costs, limits, offers and the prompt.

use super::*;

/// 2, 0.10 and 10 dollars for a million tokens.
const SONNET: Price = Price {
    input: 2 * DOLLAR,
    cached: DOLLAR / 10,
    output: 10 * DOLLAR,
};

#[test]
fn what_an_answer_costs() {
    let tokens = |input, cache_write, cached, output| Tokens {
        input,
        cache_write,
        cached,
        output,
    };
    for (used, want) in [
        (tokens(0, 0, 0, 0), 0),
        (tokens(1, 0, 0, 0), 2),
        (tokens(0, 0, 1, 0), 1), // rounded up
        (tokens(2000, 0, 4000, 1000), 4000 + 400 + 10000),
        (tokens(0, 1000, 0, 0), 2500),
    ] {
        assert_eq!(SONNET.cost(used), want, "{used:?}");
    }
    // Whatever the tokens are, the amount set aside is enough.
    assert!(SONNET.most(6000, 1000) >= SONNET.cost(tokens(0, 6000, 0, 1000)));
}

#[test]
fn who_may_ask() {
    let s = Settings {
        enabled: true,
        per_minute: 5,
        per_day: 40,
        day_budget: 5 * DOLLAR,
        month_budget: 80 * DOLLAR,
        ..Settings::default()
    };
    let u = Usage {
        cost: DOLLAR,
        ..Usage::at(NOON)
    };
    let again = Usage {
        again: true,
        ..u.clone()
    };
    let trial = Usage {
        trial: true,
        ..again.clone()
    };
    let off = Settings {
        enabled: false,
        ..s.clone()
    };
    let asked = |minute, day| Spent {
        minute,
        day,
        ..Spent::default()
    };
    let paid = |today, month| Spent {
        today,
        month,
        ..Spent::default()
    };
    let blocked = Spent {
        blocked: true,
        ..Spent::default()
    };
    let free = Spent {
        today: 4 * DOLLAR,
        month: 79 * DOLLAR,
        ..asked(4, 39)
    };
    let worn = Spent {
        blocked: true,
        ..asked(99, 99)
    };
    use kernel::Kind::{Exhausted, Forbidden, Precondition};
    for (name, s, u, b, want) in [
        ("free", &s, &u, free, None),
        (
            "off",
            &off,
            &u,
            paid(0, 0),
            Some((Precondition, "switched off")),
        ),
        ("off, but a trial", &off, &trial, worn, None),
        ("blocked", &s, &u, blocked, Some((Forbidden, ""))),
        (
            "minute",
            &s,
            &u,
            asked(5, 0),
            Some((Exhausted, "5 questions a minute")),
        ),
        (
            "day",
            &s,
            &u,
            asked(0, 40),
            Some((
                Exhausted,
                "40 questions a day; it goes on in about 12 hours",
            )),
        ),
        (
            "a second model is no second",
            &s,
            &again,
            asked(5, 40),
            None,
        ),
        (
            "budget of the day",
            &s,
            &u,
            paid(4 * DOLLAR + 1, 0),
            Some((Exhausted, "today")),
        ),
        (
            "budget of the month",
            &s,
            &u,
            paid(0, 79 * DOLLAR + 1),
            Some((Exhausted, "month")),
        ),
        (
            "a trial costs as well",
            &s,
            &trial,
            paid(5 * DOLLAR, 0),
            Some((Exhausted, "today")),
        ),
    ] {
        match (s.allow(u, &b), want) {
            (Ok(()), None) => {}
            (Err(e), Some((kind, text))) => {
                assert!(e.is(kind) && e.to_string().contains(text), "{name}: {e}");
            }
            (got, _) => panic!("{name}: {got:?}"),
        }
    }
}

#[test]
fn a_review_counts_as_several_questions() {
    let mut s = Settings {
        enabled: true,
        per_minute: 5,
        per_day: 10,
        per_address_day: 10,
        day_budget: DOLLAR,
        month_budget: DOLLAR,
        review_weight: 3,
        ..Settings::default()
    };
    let review = Usage {
        weight: 3,
        ..Usage::at(NOON)
    };
    let question = Usage {
        weight: 0,
        ..Usage::at(NOON)
    };
    let asked = |minute, day| Spent {
        minute,
        day,
        ..Spent::default()
    };
    assert!(s.allow(&review, &asked(0, 7)).is_ok(), "7 + 3 of 10");
    let e = s.allow(&review, &asked(0, 8)).unwrap_err();
    assert!(e.is(kernel::Kind::Exhausted));
    assert!(e.to_string().contains("a review counts as 3"), "{e}");
    assert!(s.allow(&question, &asked(0, 9)).is_ok(), "counts once");
    let e = s.allow(&review, &asked(3, 0)).unwrap_err();
    assert!(e.is(kernel::Kind::Exhausted), "per minute: {e}");
    s.review_weight = 0;
    assert!(s.check().is_err(), "a weight of 0");
}

#[test]
fn the_admins_are_warned_once_a_month() {
    let mut s = Settings {
        month_budget: 10 * DOLLAR,
        ..Settings::default()
    };
    assert!(!s.warn(8 * DOLLAR - 1, NOON) && s.warn(8 * DOLLAR, NOON));
    s.warned = "2026-12".into();
    let next = time::macros::datetime!(2027-01-14 12:00 UTC);
    assert!(!s.warn(10 * DOLLAR, NOON) && s.warn(10 * DOLLAR, next));
}

#[test]
fn what_is_offered() {
    let p = Provider {
        id: new_id(),
        enabled: true,
        ..Provider::default()
    };
    let m = Model {
        id: new_id(),
        provider_id: p.id,
        enabled: true,
        ..Model::default()
    };
    let mine = Function {
        id: "mine".into(),
        name: "Mine".into(),
        model: Some(m.id),
        enabled: true,
        admins_only: true,
        ..at(Place::Exercise)
    };
    let s = Set {
        settings: Settings {
            enabled: true,
            ..Settings::default()
        },
        providers: vec![p],
        models: vec![m],
        functions: vec![mine],
    };
    assert_eq!(s.all_functions().len(), built_in().len() + 1);
    let count = |s: &Set, admin| {
        let actor = Actor {
            admin,
            ..Actor::default()
        };
        s.offers(&actor).len()
    };
    // The others have no model yet.
    assert_eq!((count(&s, false), count(&s, true)), (0, 1));
    let mut off = s.clone();
    off.providers[0].enabled = false;
    assert_eq!(count(&off, true), 0, "the provider is off");
    let mut off = s;
    off.settings.enabled = false;
    assert_eq!(count(&off, true), 0, "the tutor is off");
}

#[test]
fn where_a_provider_may_be() {
    let allowed = ["https://api.anthropic.com".to_owned()];
    let mut p = Provider {
        name: " Claude ".into(),
        kind: Kind::Anthropic,
        url: "https://api.anthropic.com/".into(),
        ..Provider::default()
    };
    p.check(&allowed).unwrap();
    assert_eq!((p.name.as_str(), &p.url), ("Claude", &allowed[0]));
    for url in [
        "",
        "http://192.168.1.1",
        "https://api.anthropic.com.evil.example",
        "https://api.anthropic.com/../x",
    ] {
        p.url = url.into();
        let e = p.check(&allowed).expect_err(url);
        assert!(e.is(kernel::Kind::Invalid), "{url}: {e}");
    }
}

#[test]
fn former_instructions_are_kept() {
    let with = |instructions: &str| Function {
        name: "F".into(),
        max_output: 1000,
        instructions: instructions.into(),
        ..at(Place::Error)
    };
    let mut before = with("one");
    for next in ["two", "two", "three", "one"] {
        let mut f = with(next);
        f.change(&before, &Set::default()).unwrap();
        before = f;
    }
    assert_eq!(before.former, ["three", "two"]);
    let mut f = before.clone();
    f.model = Some(new_id());
    assert!(f.change(&before, &Set::default()).is_err(), "unknown model");
}

#[test]
fn what_a_model_is_told() {
    let ask = Function {
        name: "Ask".into(),
        ..at(Place::Question)
    };
    let mut q = Question {
        text: " why? ".into(),
        source: "a\nb".into(),
        verdict: "Does not compile".into(),
        output: format!("E{}Z", "x".repeat(2 * MAX_RUN_OUTPUT)),
        first: 2,
        last: 9,
    };
    q.check(&ask).unwrap();
    let said = |text: &str, answer| Message {
        id: new_id(),
        exercise_id: String::new(),
        text: text.into(),
        answer,
        incomplete: false,
        reported: false,
        created_at: NOON,
        parts: Parts::default(),
    };
    let before = [
        said("old", false),
        said(&"l".repeat(MAX_HISTORY - 10), true),
        said("unanswered", false),
    ];
    let got = turns(&before, &ask, &q, None);
    // The oldest did not fit, an answer without its question is left out, and two
    // questions in a row are one.
    let [
        Turn {
            answer: false,
            text,
        },
    ] = got.as_slice()
    else {
        panic!("{got:?}");
    };
    assert!(text.starts_with("unanswered\n\n<code_now>\n1| a\n2| b\n</code_now>\n"));
    assert!(text.contains("<learner>\nwhy?\n</learner>"), "{text}");
    assert!(!text.contains("selected_lines"), "{text}");
    assert!(text.len() <= MAX_RUN_OUTPUT + 500);
    // Beginning and end of the output.
    assert!(text.contains("Does not compile\nEx") && text.contains("xZ\n</last_run>"));

    let asked = |text: &str, source: &str| Question {
        text: text.into(),
        source: source.into(),
        ..Question::default()
    };
    for (name, mut bad) in [
        ("nothing asked", asked("", "a")),
        ("too long", asked(&"ä".repeat(MAX_QUESTION + 1), "")),
        ("code too long", asked("x", &"a".repeat(MAX_SOURCE + 1))),
        ("no text", asked("x", "\0")),
    ] {
        let e = bad.check(&ask).expect_err(name);
        assert!(e.is(kernel::Kind::Invalid), "{name}: {e}");
    }
    // The prompt says what the model must not have, so nobody adds it here.
    let f = Function {
        instructions: "INSTRUCTION".into(),
        ..Function::default()
    };
    let e = Exercise {
        name: "if1".into(),
        source: "SOURCE".into(),
        ..Exercise::default()
    };
    let s = system(&f, &e, &[]);
    assert!(s.contains("INSTRUCTION") && s.contains("SOURCE") && !s.contains("<hint>"));
}

#[test]
fn numbers_and_quotes_look_as_ever() {
    // A model may have them in its cache, and conversations go on.
    for (n, want) in [
        (1.0, "1"),
        (0.5, "0.5"),
        (999_999.0, "999999"),
        (1e6, "1e+06"),
        (1_234_567.5, "1.2345675e+06"),
        (0.0001, "0.0001"),
        (0.00001, "1e-05"),
        (1e100, "1e+100"),
    ] {
        assert_eq!(text::short_number(n), want);
    }
    let odd = "it's a\"\\\x7f\0\n\u{a0}e\u{301}\u{200d}😀\u{ad}\u{85}\u{e0041}";
    let want = "\"it's a\\\"\\\\\\x7f\\x00\\n\\u00a0e\\u0301\\u200d😀\\u00ad\\u0085\\U000e0041\"";
    assert_eq!(text::quoted(odd), want);
}

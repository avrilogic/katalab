//! Changes and pictures out of an answer.

use super::*;

fn lines() -> Vec<&'static str> {
    CODE.split('\n').collect()
}

#[test]
fn a_change() {
    let answer = format!(
        "Lend it.\n\n{}And then\n{}done",
        block("change 3", "    let b = &a;"),
        block("insert 4", "    println!(\"{b:?}\");")
    );
    let (words, p) = parse_all(&answer, CODE, &all());
    assert_eq!(words, "Lend it.\n\nAnd then\ndone");
    assert!(!p.change_lost);
    let c = p.change.unwrap();
    let [a, b] = c.edits.as_slice() else {
        panic!("{c:?}");
    };
    assert_eq!((a.first, a.old[0].as_str()), (3, "    let b = a;"));
    assert_eq!(a.before, "    let a = vec![1];");
    assert_eq!((b.first, b.old.len(), b.after.as_str()), (5, 0, "}"));
    let want = CODE.replacen("let b = a", "let b = &a", 1).replacen(
        "\n}",
        "\n    println!(\"{b:?}\");\n}",
        1,
    );
    assert_eq!(c.apply(&lines()), want);
    // What the function may not do is gone, and nobody hears of it.
    let draws = Function {
        may_draw: true,
        ..Function::default()
    };
    let (words, p) = parse_all(&answer, CODE, &draws);
    assert_eq!(words, "Lend it.\n\nAnd then\ndone");
    assert!(p.change.is_none() && !p.change_lost);
}

#[test]
fn where_a_change_fits() {
    let open = CODE.strip_suffix('}').unwrap();
    // None: it does not fit.
    for (name, answer, want) in [
        (
            "at the beginning",
            block("insert 0", "// new"),
            Some(format!("// new\n{CODE}")),
        ),
        (
            "at the end",
            block("insert 5", "// new"),
            Some(format!("{CODE}\n// new")),
        ),
        (
            "away with it",
            "```change 3-4\n```".into(),
            Some("fn main() {\n    let a = vec![1];\n}".into()),
        ),
        (
            "in any order",
            block("change 5", "} // 5") + &block("insert 0", "// 0"),
            Some(format!("// 0\n{CODE} // 5")),
        ),
        (
            "in front of a changed one",
            block("change 5", "} // 5") + &block("insert 4", "// 4"),
            Some(format!("{open}// 4\n}} // 5")),
        ),
        (
            "numbers copied along",
            block("change 5", "5| }//"),
            Some(format!("{CODE}//")),
        ),
        (
            "the word lines",
            block("change lines 5-5", "}//"),
            Some(format!("{CODE}//")),
        ),
        ("outside", block("change 5-6", "x"), None),
        ("line zero", block("change 0", "x"), None),
        ("backwards", block("change 4-3", "x"), None),
        ("no number", block("change", "x"), None),
        (
            "overlapping",
            block("change 2-4", "x") + &block("change 4", "y"),
            None,
        ),
        (
            "twice at one place",
            block("insert 2", "x") + &block("insert 2", "y"),
            None,
        ),
        ("nothing new", block("change 5", "}"), None),
        ("cut off", "```change 3\n    let b".into(), None),
        (
            "one good, one bad",
            block("change 3", "x") + &block("change 99", "y"),
            None,
        ),
        ("everything gone", "```change 1-5\n```".into(), None),
        ("too long", block("change 3", &"x".repeat(MAX_SOURCE)), None),
        ("many", block("insert 1", "x").repeat(13), None),
    ] {
        let (_, p) = parse_all(&answer, CODE, &all());
        assert_eq!(p.change_lost, want.is_none(), "{name}");
        assert_eq!(p.change.map(|c| c.apply(&lines())), want, "{name}");
    }
    let (_, p) = parse_all("only words, and ```rust\nlet x;\n```", CODE, &all());
    assert_eq!(p, Parts::default());
}

/// Every example in the rules must be one that is taken.
#[test]
fn examples_of_the_rules() {
    let long = "x\n".repeat(20);
    let examples: Vec<&str> = DRAW_RULES.split("```picture\n").skip(1).collect();
    assert_eq!(examples.len(), 6);
    for after in examples {
        let (data, _) = after.split_once("\n```").unwrap();
        let (_, p) = parse_all(&block("picture", data), &long, &all());
        assert_eq!(p.pictures.len(), 1, "not taken: {data}");
    }
}

/// The pictures of an answer that is one picture.
fn pictures(data: &str) -> Vec<Picture> {
    parse_all(&block("picture", data), CODE, &all()).1.pictures
}

/// One step with this stack and heap.
fn step(stack: &str, heap: &str) -> String {
    format!(
        r#"{{"kind":"memory","title":"t","steps":[{{"line":1,"text":"x","stack":{stack},"heap":{heap}}}]}}"#
    )
}

fn many(n: usize, s: &str) -> String {
    format!("[{}]", vec![s; n].join(","))
}

fn stack(p: &[Picture]) -> &[Frame] {
    &p[0].memory.as_ref().unwrap().steps[0].stack
}

#[test]
fn pictures_of_the_code() {
    let p = pictures(
        r#"{"kind":"lives","title":"b outlives","values":[{"name":"a","first":2,"last":3},{"name":"b","first":3,"last":4,"borrows":"a"}],"code":["<script>"],"firstLine":99}"#,
    );
    let lives = p[0].lives.as_ref().unwrap();
    // The code comes from the learner.
    assert_eq!(lives.first_line, 2);
    assert_eq!(lives.code, lines()[1..4]);

    let page = block(
        "picture",
        r#"{"kind":"page","page":"ownership-moved","title":"<b>x</b>","href":"https://evil.example"}"#,
    );
    let (_, p) = parse_all(&page.repeat(3), CODE, &all());
    assert_eq!(p.pictures.len(), 2);
    assert_eq!(p.pictures[0].title, "Who cleans up this memory?");
    let href = &p.pictures[0].page.as_ref().unwrap().href;
    assert!(href.starts_with("/explained/"), "{href}");
    let (_, p) = parse_all(&page, CODE, &Function::default());
    assert!(p.pictures.is_empty(), "this function may not draw");

    let p = pictures(&step(
        r#"[{"name":"main","variables":[{"name":"a","to":"gone"}]}]"#,
        "[]",
    ));
    assert_eq!(p.len(), 1, "an address may lead nowhere");
    let p = pictures(&step(
        r#"[{"name":"main","variables":[{"name":"n","value":"1"},{"name":"p","to":"n"}]},{"name":"f","variables":[{"name":"n","to":"main.n"}]}]"#,
        "[]",
    ));
    for v in [&stack(&p)[0].variables[1], &stack(&p)[1].variables[0]] {
        assert_eq!((v.frame, v.row), (1, 1), "{v:?}");
    }
    // A name may be there twice, an address may lead to what is not shown.
    let p = pictures(&step(
        r#"[{"name":"f","variables":[{"name":"v","moved":true},{"name":"v","to":"list"},{"name":"r","to":"nowhere"}]},{"name":"f","variables":[]}]"#,
        r#"[{"id":"list","cells":["1"],"state":"live"}]"#,
    ));
    let v = &stack(&p)[0].variables[2];
    assert_eq!((v.to.as_str(), v.value.as_str()), ("", "address"));

    // Long texts are cut, and lines in them become spaces.
    let long = format!(r#"[{{"name":"{}","variables":[]}}]"#, "ä".repeat(99));
    let p = pictures(&step(&long, "[]"));
    assert_eq!(stack(&p)[0].name.chars().count(), 30);
    assert_eq!(label("a\n\0b\u{85} c", 80), "a b c");
}

#[test]
fn what_is_no_picture() {
    let of = |values: &str| format!(r#"{{"kind":"lives","title":"t","values":{values}}}"#);
    let blank = r#"{"line":1,"text":"x"}"#;
    let cell = r#"{"id":"a","cells":["1"],"state":"live"}"#;
    for (name, bad) in [
        ("no JSON", "<svg onload=alert(1)>".into()),
        ("empty", "{}".into()),
        ("unknown kind", r#"{"kind":"html","title":"t"}"#.into()),
        (
            "unknown page",
            r#"{"kind":"page","page":"../account"}"#.into(),
        ),
        (
            "no steps",
            r#"{"kind":"memory","title":"t","steps":[]}"#.into(),
        ),
        (
            "too many steps",
            format!(
                r#"{{"kind":"memory","title":"t","steps":{}}}"#,
                many(9, blank)
            ),
        ),
        (
            "no title",
            format!(r#"{{"kind":"memory","steps":[{blank}]}}"#),
        ),
        (
            "a line that is not",
            r#"{"kind":"memory","title":"t","steps":[{"line":6,"text":"x"}]}"#.into(),
        ),
        (
            "unknown state",
            step("[]", r#"[{"id":"a","cells":["1"],"state":"x"}]"#),
        ),
        ("two of one name", step("[]", &many(2, cell))),
        (
            "too many cells",
            step(
                "[]",
                &format!(
                    r#"[{{"id":"a","cells":{},"state":"live"}}]"#,
                    many(9, r#""1""#)
                ),
            ),
        ),
        (
            "too many variables",
            step(
                &format!(
                    r#"[{{"name":"main","variables":{}}}]"#,
                    many(7, r#"{"name":"a"}"#)
                ),
                "[]",
            ),
        ),
        ("nobody lives", of("[]")),
        (
            "lives backwards",
            of(r#"[{"name":"a","first":3,"last":2}]"#),
        ),
        ("lives too long", of(r#"[{"name":"a","first":1,"last":6}]"#)),
        (
            "borrows from a ghost",
            of(r#"[{"name":"a","first":1,"last":2,"borrows":"b"}]"#),
        ),
        (
            "borrows from itself",
            of(r#"[{"name":"a","first":1,"last":2,"borrows":"a"}]"#),
        ),
        (
            "trouble without a word",
            of(r#"[{"name":"a","first":1,"last":2}],"troubleLine":2"#),
        ),
        (
            "a number as a text",
            r#"{"kind":"lives","title":7,"values":[]}"#.into(),
        ),
        (
            "too large",
            format!(
                r#"{{"kind":"memory","title":"{}","steps":[{blank}]}}"#,
                "x".repeat(17 << 10)
            ),
        ),
    ] {
        let answer = format!("before\n{}after", block("picture", &bad));
        let (words, p) = parse_all(&answer, CODE, &all());
        assert!(p.pictures.is_empty(), "{name} was taken");
        assert_eq!(words, "before\nafter", "{name}");
    }
}

#[test]
fn a_model_may_write_null_and_keys_in_any_case() {
    let p = pictures(
        r#"{"Kind":"lives","title":"t","page":null,"values":[{"name":"a","first":1,"last":2,"borrows":null}],"troubleline":2,"trouble":"x"}"#,
    );
    assert_eq!(p[0].lives.as_ref().unwrap().trouble_line, 2);
    let p = pictures(&step(r#"[{"name":"f","variables":null}]"#, "null"));
    assert!(stack(&p)[0].variables.is_empty());
}

#[test]
fn the_pages() {
    let mut seen = Vec::new();
    for p in PAGES.iter() {
        assert!(!p.id.is_empty() && !p.title.is_empty() && !p.about.is_empty());
        assert!(p.href.starts_with("/explained/"), "{p:?}");
        assert!(!seen.contains(&&p.id), "{p:?}");
        seen.push(&p.id);
    }
}

/// What is stored comes back as it was, also what the Go program stored.
#[test]
fn parts_as_json() {
    let answer =
        block("change 3", "x") + &block("picture", r#"{"kind":"page","page":"lifetimes"}"#);
    let (_, p) = parse_all(&answer, CODE, &all());
    let data = serde_json::to_string(&p).unwrap();
    assert_eq!(serde_json::from_str::<Parts>(&data).unwrap(), p, "{data}");
    assert_eq!(p.change.unwrap().edits[0].new, ["x"]);
    assert_eq!(p.pictures[0].page.as_ref().unwrap().id, "lifetimes");
    assert_eq!(serde_json::to_string(&Parts::default()).unwrap(), "{}");

    let old = r#"{"change":{"edits":[{"first":1,"new":["x"]}],"check":"passed"},"pictures":[{"title":"t","memory":{"steps":[{"line":1,"text":"x","stack":null,"heap":null}]}}],"changeLost":true}"#;
    let p: Parts = serde_json::from_str(old).unwrap();
    assert_eq!(p.change.unwrap().check, Some(Check::Passed));
    assert!(p.change_lost && stack(&p.pictures).is_empty());
}

/// Whatever it is cut to, an answer breaks nothing.
#[test]
fn any_answer_is_read() {
    let answer = format!(
        "ä {}{}{}{}```insert 5\n\n```",
        block("change 1-2", "x"),
        block("picture", "{}"),
        block("review", "{\"points\":[null]}"),
        block("change 99999-4", "ö\0")
    );
    for (i, _) in answer.char_indices() {
        for part in [&answer[..i], &answer[i..]] {
            let (words, p) = parse_all(&clean(part), CODE, &all());
            assert!(valid(&words));
            if let Some(c) = p.change {
                c.apply(&lines());
            }
        }
    }
}

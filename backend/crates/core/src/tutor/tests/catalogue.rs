//! Finished pictures.

use super::*;

#[test]
fn the_prepared_pictures() {
    let mut seen = Vec::new();
    for p in PREPARED.iter() {
        assert!(!p.id.is_empty() && !p.about.is_empty(), "{p:?}");
        assert!(["rust", "c", ""].contains(&p.language.as_str()), "{p:?}");
        assert!(!seen.contains(&&p.id), "{} is there twice", p.id);
        seen.push(&p.id);
        assert!(p.picture.title.len() <= 60, "{}: the title is long", p.id);
        // Every address of a prepared picture leads somewhere.
        let steps = p.picture.memory.iter().flat_map(|m| &m.steps);
        for v in steps.flat_map(|s| &s.stack).flat_map(|f| &f.variables) {
            assert_ne!(v.value, "address", "{}: {} leads to nothing", p.id, v.name);
        }
    }
    assert!(seen.len() >= 10, "only {}", seen.len());
}

/// What an admin gets to edit is taken back as it was, for every kind.
#[test]
fn data_comes_back() {
    let lives = block(
        "picture",
        r#"{"kind":"lives","title":"b","values":[{"name":"a","first":2,"last":3},{"name":"b","first":3,"last":4,"borrows":"a"}],"troubleLine":4,"trouble":"<gone>"}"#,
    );
    let (_, parts) = parse_all(&lives, CODE, &all());
    assert_eq!(parts.pictures.len(), 1);
    let prepared = PREPARED.iter().map(|p| &p.picture);
    for p in prepared.chain(&parts.pictures) {
        let data = p.data();
        assert_eq!(read_data(&data).as_ref(), Some(p), "{data}");
    }
}

fn saved(exercise: &str, language: &str, about: &str) -> SavedPicture {
    SavedPicture {
        id: new_id(),
        exercise_id: exercise.into(),
        language: language.into(),
        about: about.into(),
        picture: Picture {
            title: about.into(),
            ..Picture::default()
        },
        published: true,
        shown: 0,
        created_at: NOON,
    }
}

#[test]
fn what_a_model_can_choose_from() {
    let e = Exercise {
        id: "rustlings/if1".into(),
        language: "rust".into(),
        ..Exercise::default()
    };
    let here = saved(&e.id, "rust", "here");
    let there = saved("rustlings/if2", "rust", "there");
    let c = saved("clings/x", "c", "in C");
    let list = offered(&[c, there, here.clone()], &e);
    assert!(list.iter().all(|o| o.language != "c"));
    let mine: Vec<&Offered> = list.iter().filter(|o| o.saved.is_some()).collect();
    assert_eq!(mine.len(), 2);
    assert_eq!(mine[0].about, "here");
    assert_ne!(mine[0].id, mine[1].id);
    let many: Vec<SavedPicture> = (0..100).map(|_| saved("", "", "")).collect();
    assert_eq!(offered(&many, &e).len(), MAX_OFFERED);

    let data = format!(r#"{{"kind":"saved","picture":"{}"}}"#, mine[0].id);
    let answer = block("picture", &data);
    let (_, p, used) = parse(&answer, CODE, &all(), &list, None);
    assert!(p.pictures[0].saved && p.pictures[0].title == "here");
    assert_eq!(used.len(), 1);
    assert_eq!(used[0].saved, Some(here.id));
    let (_, p, used) = parse(&answer, CODE, &all(), &[], None);
    // Only what was offered can be chosen.
    assert!(p.pictures.is_empty() && used.is_empty());
    let line = format!("- {}: here\n", mine[0].id);
    assert!(system(&all(), &e, &list).contains(&line));
    let text = system(&Function::default(), &e, &list);
    assert!(!text.contains("Finished pictures"), "it may not draw");
}

#[test]
fn a_picture_alone_has_no_lines() {
    let p = Picture {
        memory: Some(Memory {
            steps: vec![MemoryStep {
                line: 5,
                text: "x".into(),
                ..MemoryStep::default()
            }],
        }),
        ..Picture::default()
    };
    assert_eq!(p.alone().memory.unwrap().steps[0].line, 0);
}

#[test]
fn bytes_sequences_and_flows() {
    let cells = vec![r#"{"text":"a"}"#; 33].join(",");
    for (name, body, ok) in [
        (
            "bytes",
            r#""kind":"bytes","rows":[{"label":"s","cells":[{"text":"a","of":"a"},{"text":""}]}]"#,
            true,
        ),
        ("no rows", r#""kind":"bytes","rows":[]"#, false),
        (
            "a row of nothing",
            r#""kind":"bytes","rows":[{"label":"s","cells":[]}]"#,
            false,
        ),
        (
            "too many bytes",
            &format!(r#""kind":"bytes","rows":[{{"label":"s","cells":[{cells}]}}]"#),
            false,
        ),
        (
            "sequence",
            r#""kind":"sequence","parties":["a","b"],"messages":[{"from":"a","text":"alone"},{"from":"a","to":"b","text":"x","bad":true}]"#,
            true,
        ),
        (
            "one party",
            r#""kind":"sequence","parties":["a"],"messages":[{"from":"a","to":"a","text":"x"}]"#,
            false,
        ),
        (
            "the same party twice",
            r#""kind":"sequence","parties":["a","a"],"messages":[{"from":"a","to":"a","text":"x"}]"#,
            false,
        ),
        (
            "a message to nobody",
            r#""kind":"sequence","parties":["a","b"],"messages":[{"from":"a","to":"c","text":"x"}]"#,
            false,
        ),
        (
            "a message of nothing",
            r#""kind":"sequence","parties":["a","b"],"messages":[{"from":"a","to":"b"}]"#,
            false,
        ),
        (
            "flow",
            r#""kind":"flow","nodes":[{"id":"a","text":"A"},{"id":"b","text":"B"}],"edges":[{"from":"a","to":"b"},{"from":"b","to":"a"}]"#,
            true,
        ),
        (
            "one node",
            r#""kind":"flow","nodes":[{"id":"a","text":"A"}],"edges":[{"from":"a","to":"a"}]"#,
            false,
        ),
        (
            "a node without a text",
            r#""kind":"flow","nodes":[{"id":"a"},{"id":"b","text":"B"}],"edges":[{"from":"a","to":"b"}]"#,
            false,
        ),
        (
            "an edge to nowhere",
            r#""kind":"flow","nodes":[{"id":"a","text":"A"},{"id":"b","text":"B"}],"edges":[{"from":"a","to":"c"}]"#,
            false,
        ),
        (
            "no edge",
            r#""kind":"flow","nodes":[{"id":"a","text":"A"},{"id":"b","text":"B"}],"edges":[]"#,
            false,
        ),
    ] {
        let answer = block("picture", &format!(r#"{{"title":"t",{body}}}"#));
        let (_, p) = parse_all(&answer, CODE, &all());
        assert_eq!(p.pictures.len() == 1, ok, "{name}");
    }
}

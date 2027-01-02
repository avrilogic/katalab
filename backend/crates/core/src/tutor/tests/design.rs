//! Reviews and diagrams of design tasks.

use super::*;

fn shortener() -> Design {
    let step = |id: &str, title: &str| Step {
        id: id.into(),
        title: title.into(),
    };
    let point = |id: &str, text: &str, must| Point {
        id: id.into(),
        text: text.into(),
        must,
        lesson: String::new(),
    };
    Design {
        product: "A link shortener".into(),
        requirements: "Short links that redirect.".into(),
        steps: vec![
            step("requirements", "Requirements"),
            step("api", "Interface"),
            step("diagram", "Diagram"),
        ],
        rubric: vec![
            point("api", "Two calls", true),
            point("cache", "A cache for redirects", true),
            point("analytics", "Counts clicks", false),
        ],
        max_boxes: 4,
        max_arrows: 4,
    }
}

/// Parses an answer about that task.
fn read(answer: &str, place: Place) -> (String, Parts) {
    let (words, parts, _) = parse(answer, "{}", &at(place), &[], Some(&shortener()));
    (words, parts)
}

/// An answer with a review of these points: id, state, text.
fn review(points: &[(&str, &str, &str)]) -> String {
    let each = points
        .iter()
        .map(|(id, state, text)| format!(r#"{{"id":"{id}","state":"{state}","text":"{text}"}}"#));
    let all: Vec<String> = each.collect();
    format!(
        "Good start.\n```review\n{{\"points\":[{}]}}\n```",
        all.join(",")
    )
}

#[test]
fn a_review() {
    let full = review(&[
        ("api", "covered", "Clear."),
        ("cache", "covered", "Yes."),
        ("analytics", "missing", "No counts."),
    ]);
    let (words, p) = read(&full, Place::Review);
    let r = p.review.unwrap();
    assert!(r.done && !p.review_lost && r.points.len() == 3);
    assert_eq!(words, "Good start.");
    // Order of the rubric, whatever the order of the answer.
    let (_, p) = read(
        &review(&[
            ("analytics", "partly", "Some."),
            ("cache", "missing", "None."),
            ("api", "covered", "Clear."),
        ]),
        Place::Review,
    );
    let r = p.review.unwrap();
    assert!(!r.done, "a must-have is missing");
    assert_eq!((r.points[0].id.as_str(), r.points[0].must), ("api", true));
    let x = |id, state| (id, state, "x");
    for (name, answer) in [
        ("no block", "It is all fine, full marks.".to_owned()),
        (
            "a point missing",
            review(&[x("api", "covered"), x("cache", "covered")]),
        ),
        (
            "a point twice",
            review(&[
                x("api", "covered"),
                x("api", "covered"),
                x("cache", "covered"),
            ]),
        ),
        (
            "an unknown point",
            review(&[
                x("api", "covered"),
                x("cache", "covered"),
                x("bonus", "covered"),
            ]),
        ),
        (
            "an unknown state",
            review(&[
                x("api", "perfect"),
                x("cache", "covered"),
                x("analytics", "covered"),
            ]),
        ),
        (
            "no text",
            review(&[
                ("api", "covered", " "),
                x("cache", "covered"),
                x("analytics", "covered"),
            ]),
        ),
        ("not JSON", "```review\nall covered\n```".into()),
        ("cut off", "```review\n{\"points\":[".into()),
    ] {
        let (_, p) = read(&answer, Place::Review);
        assert!(p.review.is_none() && p.review_lost, "{name}: {p:?}");
    }
    // Only the review may review, and only on a design task.
    let (_, p) = read(&full, Place::Question);
    assert!(p.review.is_none() && !p.review_lost, "a question: {p:?}");
    let (_, p) = parse_all(&full, "fn main() {}", &at(Place::Review));
    assert!(p.review.is_none(), "code: {p:?}");
    // Long texts are cut, markup stays text.
    let long = "<b>x</b>".repeat(200);
    let (_, p) = read(
        &review(&[
            ("api", "covered", &long),
            x("cache", "covered"),
            x("analytics", "covered"),
        ]),
        Place::Review,
    );
    let text = &p.review.unwrap().points[0].text;
    assert!(text.chars().count() <= 500 && text.starts_with("<b>x</b>"));
}

#[test]
fn a_suggested_diagram() {
    let like = |data: &str| format!("Like this:\n```diagram\n{data}\n```");
    let ok = like(
        r#"{"boxes":[{"id":"a","kind":"client","label":"Browser","x":10,"y":10},{"id":"b","kind":"database","db":"key_value","label":"Links","x":300,"y":10}],"arrows":[{"from":"a","to":"b","label":"read"}]}"#,
    );
    let (_, p) = read(&ok, Place::Question);
    assert_eq!(p.diagram.unwrap().boxes.len(), 2);
    let five = ["a", "b", "c", "d", "e"]
        .map(|id| format!(r#"{{"id":"{id}","kind":"service","x":1,"y":1}}"#))
        .join(",");
    for (name, boxes, arrows) in [
        (
            "unknown kind",
            r#"{"id":"a","kind":"mainframe","label":"x","x":1,"y":1}"#,
            "",
        ),
        (
            "db on a service",
            r#"{"id":"a","kind":"service","db":"graph","label":"x","x":1,"y":1}"#,
            "",
        ),
        (
            "arrow to nowhere",
            r#"{"id":"a","kind":"service","label":"x","x":1,"y":1}"#,
            r#"{"from":"a","to":"z"}"#,
        ),
        (
            "id twice",
            r#"{"id":"a","kind":"service","label":"x","x":1,"y":1},{"id":"a","kind":"cache","label":"y","x":1,"y":1}"#,
            "",
        ),
        ("too many boxes", &five, ""),
        (
            "off the canvas",
            r#"{"id":"a","kind":"service","label":"x","x":-5,"y":1}"#,
            "",
        ),
        ("empty", "", ""),
    ] {
        let data = format!(r#"{{"boxes":[{boxes}],"arrows":[{arrows}]}}"#);
        let (_, p) = read(&like(&data), Place::Question);
        assert!(p.diagram.is_none(), "{name}: {p:?}");
    }
    // Not for code, and no pictures or changes on a design task.
    let (_, p) = parse_all(&ok, "x", &at(Place::Question));
    assert!(p.diagram.is_none(), "a diagram on code");
    let both =
        block("picture", r#"{"kind":"page","page":"ownership-moved"}"#) + &block("change 1-1", "x");
    let f = Function {
        place: Place::Question,
        ..all()
    };
    let (_, p, _) = parse(&both, "{}", &f, &[], Some(&shortener()));
    assert_eq!(p, Parts::default());
}

#[test]
fn a_design_as_text() {
    let source = r#"{"v":1,"steps":{"requirements":"Shorten links","api":""},"diagram":{"boxes":[{"id":"b1","kind":"service","label":"API","x":1,"y":1,"capacity":500},{"id":"b2","kind":"database","db":"relational","label":"","x":1,"y":1}],"arrows":[{"from":"b1","to":"b2","label":"writes"},{"from":"b1","to":"gone"}]}}"#;
    let d = shortener();
    let text = read_work(source).text(&d);
    for want in [
        "## Requirements\nShorten links",
        "## Interface\n(empty)",
        r#"box "API" (service), 500 requests a second"#,
        r#"box "b2" (database, relational)"#,
        r#"arrow "API" → "b2": writes"#,
    ] {
        assert!(text.contains(want), "missing {want:?} in\n{text}");
    }
    assert!(
        !text.contains("gone"),
        "an arrow to a box that is not there"
    );
    let none = read_work("not json").text(&d);
    assert!(none.contains("## High-level diagram\n(empty)"), "{none}");

    let f = Function {
        instructions: "Review.".into(),
        ..at(Place::Review)
    };
    let e = Exercise {
        name: "Shortener".into(),
        ..Exercise::default()
    };
    let system = design_system(&f, &e, &d);
    for want in [
        "```review",
        r#"id "cache" (must-have)"#,
        r#"id "analytics" (good idea)"#,
        "at most 4 boxes",
    ] {
        assert!(system.contains(want), "missing {want:?}");
    }
    let question = design_system(&at(Place::Question), &e, &d);
    assert!(!question.contains("Writing the review"));
}

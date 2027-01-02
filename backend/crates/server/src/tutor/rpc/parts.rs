//! Messages and what they hold besides words, as the page gets them.

use katalab_api::v1 as pb;
use katalab_core::tutor::{
    Bytes, Change, Check, Diagram, Flow, GONE, Lives, Memory, Message, Picture, Place, Review,
    Sequence, Variable,
};
use pb::__buffa::oneof::tutor_picture::Kind;

use crate::rpcx::time;

pub fn place(p: Place) -> pb::TutorPlace {
    match p {
        Place::Unknown => pb::TutorPlace::TUTOR_PLACE_UNSPECIFIED,
        Place::Error => pb::TutorPlace::TUTOR_PLACE_ERROR,
        Place::Selection => pb::TutorPlace::TUTOR_PLACE_SELECTION,
        Place::Exercise => pb::TutorPlace::TUTOR_PLACE_EXERCISE,
        Place::Question => pb::TutorPlace::TUTOR_PLACE_QUESTION,
        Place::Solved => pb::TutorPlace::TUTOR_PLACE_SOLVED,
        Place::ForYou => pb::TutorPlace::TUTOR_PLACE_FOR_YOU,
        Place::Review => pb::TutorPlace::TUTOR_PLACE_DESIGN_REVIEW,
    }
}

/// A number that the core has found to be small, or a place in a short list.
fn int(n: impl TryInto<i32>) -> i32 {
    n.try_into().unwrap_or(i32::MAX)
}

pub fn message(m: &Message) -> pb::TutorMessage {
    let p = &m.parts;
    pb::TutorMessage {
        id: m.id.to_string(),
        text: m.text.clone(),
        answer: m.answer,
        incomplete: m.incomplete,
        reported: m.reported,
        created_at: time(m.created_at).into(),
        change: p.change.as_ref().map(change).into(),
        pictures: p.pictures.iter().map(picture).collect(),
        change_lost: p.change_lost,
        review: p.review.as_ref().map(review).into(),
        review_lost: p.review_lost,
        diagram: p.diagram.as_ref().map(diagram).into(),
        ..Default::default()
    }
}

fn review(r: &Review) -> pb::TutorReview {
    let points = r.points.iter().map(|p| pb::TutorReviewPoint {
        id: p.id.clone(),
        state: p.state.clone(),
        text: p.text.clone(),
        point: p.point.clone(),
        must: p.must,
        lesson: p.lesson.clone(),
        ..Default::default()
    });
    pb::TutorReview {
        points: points.collect(),
        done: r.done,
        ..Default::default()
    }
}

fn change(c: &Change) -> pb::TutorChange {
    let edits = c.edits.iter().map(|e| pb::TutorEdit {
        first_line: int(e.first),
        old: e.old.clone(),
        new: e.new.clone(),
        before: e.before.clone(),
        after: e.after.clone(),
        ..Default::default()
    });
    let check = match c.check {
        None => pb::TutorCheck::TUTOR_CHECK_UNSPECIFIED,
        Some(Check::Passed) => pb::TutorCheck::TUTOR_CHECK_PASSED,
        Some(Check::Failed) => pb::TutorCheck::TUTOR_CHECK_FAILED,
    };
    pb::TutorChange {
        edits: edits.collect(),
        check: check.into(),
        ..Default::default()
    }
}

fn diagram(d: &Diagram) -> pb::TutorDiagram {
    let boxes = d.boxes.iter().map(|b| pb::DiagramBox {
        id: b.id.clone(),
        kind: b.kind.clone(),
        label: b.label.clone(),
        db: b.db.clone(),
        x: b.x,
        y: b.y,
        capacity: b.capacity,
        latency: b.latency,
        ..Default::default()
    });
    let arrows = d.arrows.iter().map(|a| pb::DiagramArrow {
        from: a.from.clone(),
        to: a.to.clone(),
        label: a.label.clone(),
        ..Default::default()
    });
    pb::TutorDiagram {
        boxes: boxes.collect(),
        arrows: arrows.collect(),
        ..Default::default()
    }
}

pub fn picture(p: &Picture) -> pb::TutorPicture {
    let kind: Option<Kind> = None
        .or_else(|| p.bytes.as_ref().map(|b| bytes(b).into()))
        .or_else(|| p.sequence.as_ref().map(|s| sequence(s).into()))
        .or_else(|| p.flow.as_ref().map(|f| flow(f).into()))
        .or_else(|| {
            let page = |href: &String| pb::TutorPage {
                href: href.clone(),
                ..Default::default()
            };
            p.page.as_ref().map(|p| page(&p.href).into())
        })
        .or_else(|| p.lives.as_ref().map(|l| lives(l).into()))
        .or_else(|| p.memory.as_ref().map(|m| memory(m).into()));
    pb::TutorPicture {
        title: p.title.clone(),
        saved: p.saved,
        kind,
        ..Default::default()
    }
}

fn bytes(b: &Bytes) -> pb::TutorBytes {
    let rows = b.rows.iter().map(|r| {
        let cells = r.cells.iter().map(|c| pb::TutorByteCell {
            text: c.text.clone(),
            of: c.of.clone(),
            ..Default::default()
        });
        pb::TutorByteRow {
            label: r.label.clone(),
            cells: cells.collect(),
            ..Default::default()
        }
    });
    pb::TutorBytes {
        rows: rows.collect(),
        note: b.note.clone(),
        ..Default::default()
    }
}

/// Where something is in a list; -1 if it is not there.
fn at<T>(list: &[T], is: impl Fn(&T) -> bool) -> i32 {
    list.iter().position(is).map_or(-1, int)
}

fn sequence(s: &Sequence) -> pb::TutorSequence {
    let party = |name: &str| at(&s.parties, |p| p == name);
    let messages = s.messages.iter().map(|m| pb::TutorSignal {
        from: party(&m.from),
        to: party(&m.to),
        text: m.text.clone(),
        bad: m.bad,
        ..Default::default()
    });
    pb::TutorSequence {
        parties: s.parties.clone(),
        messages: messages.collect(),
        ..Default::default()
    }
}

fn flow(f: &Flow) -> pb::TutorFlow {
    let node = |id: &str| at(&f.nodes, |n| n.id == id);
    let nodes = f.nodes.iter().map(|n| pb::TutorNode {
        text: n.text.clone(),
        choice: n.choice,
        ..Default::default()
    });
    let edges = f.edges.iter().map(|e| pb::TutorEdge {
        from: node(&e.from),
        to: node(&e.to),
        text: e.text.clone(),
        ..Default::default()
    });
    pb::TutorFlow {
        nodes: nodes.collect(),
        edges: edges.collect(),
        ..Default::default()
    }
}

fn lives(l: &Lives) -> pb::TutorLives {
    let lives = l.values.iter().map(|v| pb::TutorLife {
        name: v.name.clone(),
        first_line: int(v.first),
        last_line: int(v.last),
        borrows: v.borrows.clone(),
        ..Default::default()
    });
    pb::TutorLives {
        first_line: int(l.first_line),
        code: l.code.clone(),
        lives: lives.collect(),
        trouble_line: int(l.trouble_line),
        trouble: l.trouble.clone(),
        ..Default::default()
    }
}

fn variable(v: &Variable) -> pb::TutorVariable {
    let dangling = v.to == GONE;
    let block = !dangling && v.frame <= 0;
    pb::TutorVariable {
        name: v.name.clone(),
        value: v.value.clone(),
        to: if block { v.to.clone() } else { String::new() },
        dangling,
        moved: v.moved,
        to_frame: int(v.frame),
        to_variable: int(v.row),
        ..Default::default()
    }
}

fn memory(m: &Memory) -> pb::TutorMemory {
    let steps = m.steps.iter().map(|s| {
        let stack = s.stack.iter().map(|f| pb::TutorFrame {
            name: f.name.clone(),
            variables: f.variables.iter().map(variable).collect(),
            ..Default::default()
        });
        let heap = s.heap.iter().map(|b| {
            let state = match b.state.as_str() {
                "live" => pb::TutorBlockState::TUTOR_BLOCK_STATE_LIVE,
                "freed" => pb::TutorBlockState::TUTOR_BLOCK_STATE_FREED,
                "lost" => pb::TutorBlockState::TUTOR_BLOCK_STATE_LOST,
                _ => pb::TutorBlockState::TUTOR_BLOCK_STATE_UNSPECIFIED,
            };
            pb::TutorBlock {
                id: b.id.clone(),
                cells: b.cells.clone(),
                state: state.into(),
                ..Default::default()
            }
        });
        pb::TutorMemoryStep {
            line: int(s.line),
            text: s.text.clone(),
            stack: stack.collect(),
            heap: heap.collect(),
            ..Default::default()
        }
    });
    pb::TutorMemory {
        steps: steps.collect(),
        ..Default::default()
    }
}

//! What is said, shown, paid and kept.

mod catalogue;
mod design;
mod parts;
mod rules;
mod service;

use super::text::{label, valid};
use super::*;
use crate::kernel::{self, Actor, Time, Uuid};

const NOON: Time = time::macros::datetime!(2026-12-14 12:00 UTC);

const CODE: &str = "fn main() {\n    let a = vec![1];\n    let b = a;\n    println!(\"{a:?}\");\n}";

/// May do everything with code.
fn all() -> Function {
    Function {
        may_change: true,
        may_draw: true,
        ..Function::default()
    }
}

fn at(place: Place) -> Function {
    Function {
        place,
        ..Function::default()
    }
}

fn block(head: &str, body: &str) -> String {
    format!("```{head}\n{body}\n```\n")
}

/// Without finished pictures and a design.
fn parse_all(answer: &str, source: &str, f: &Function) -> (String, Parts) {
    let (words, parts, _) = parse(answer, source, f, &[], None);
    (words, parts)
}

fn new_id() -> Uuid {
    Uuid::now_v7()
}

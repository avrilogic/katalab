//! Writes the programs that check a problem (spec 009): the learner's function, the inputs
//! as literals or generators of its language, one timed call per case, and the results
//! behind a marker. The clock calls and generators in it are text for the sandbox.
//!
//! The limits of the problems are measured with these programs and compilers name their
//! lines, so a change here is a change for every learner.

mod c;
mod cpp;
mod golang;
mod python;
mod rust;

use std::collections::BTreeMap;

use super::json::quoted;
use super::{Gen, Json, Param, Problem, Type};
use crate::kernel::{Result, fault};

/// Implements [`super::Harness`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Writer;

impl super::Harness for Writer {
    /// Puts the harness of a language around the learner's source. It calls the function
    /// for the cases given and prints each result as one line: marker, then [index, result,
    /// milliseconds] as JSON.
    fn compose(
        &self,
        language: &str,
        source: &str,
        problem: &Problem,
        cases: &[usize],
        marker: &str,
    ) -> Result<(String, BTreeMap<String, String>)> {
        let calls = cases.iter().map(|n| Call::new(problem, *n));
        let h = Program {
            p: problem,
            calls: calls.collect::<Result<_>>()?,
            marker,
        };
        let around = match language {
            "python" => h.python(),
            "go" => {
                let files = [("harness.go".to_owned(), h.golang())];
                return Ok((source.to_owned(), files.into()));
            }
            "rust" => h.rust(),
            "cpp" => h.cpp(),
            "c" => h.c(),
            _ => return Err(fault(format!("no harness for {language:?}"))),
        };
        Ok((source.to_owned() + &around, BTreeMap::new()))
    }
}

/// What a harness is written from.
struct Program<'a> {
    p: &'a Problem,
    calls: Vec<Call<'a>>,
    marker: &'a str,
}

/// One call of the function: a case by its index, and an argument per parameter.
struct Call<'a> {
    case: usize,
    args: Vec<Arg<'a>>,
}

/// An argument: a value, or how the program makes it.
enum Arg<'a> {
    Value(&'a Json),
    Ints {
        count: i64,
        min: i64,
        max: i64,
        seed: u64,
    },
    Text {
        length: i64,
        alphabet: &'a str,
        seed: u64,
    },
}

impl<'a> Call<'a> {
    fn new(p: &'a Problem, case: usize) -> Result<Call<'a>> {
        let c = &p.cases[case];
        let (verb, args): (_, Vec<Arg>) = match c.generate.is_empty() {
            true => ("has", c.args.iter().map(Arg::Value).collect()),
            false => ("generates", c.generate.iter().map(Arg::from).collect()),
        };
        let (n, params) = (args.len(), p.params.len());
        if n != params {
            let msg = format!("case {case} {verb} {n} arguments for {params} parameters");
            return Err(fault(msg));
        }
        Ok(Call { case, args })
    }
}

impl<'a> From<&'a Gen> for Arg<'a> {
    fn from(g: &'a Gen) -> Arg<'a> {
        match g {
            Gen::Value(v) => Arg::Value(v),
            &Gen::Ints {
                count,
                min,
                max,
                seed,
            } => Arg::Ints {
                count,
                min,
                max,
                seed,
            },
            Gen::Text {
                length,
                alphabet,
                seed,
            } => Arg::Text {
                length: *length,
                alphabet,
                seed: *seed,
            },
        }
    }
}

impl Program<'_> {
    fn args(&self) -> impl Iterator<Item = &Arg<'_>> {
        self.calls.iter().flat_map(|c| &c.args)
    }

    /// Whether some case makes ints.
    fn makes_ints(&self) -> bool {
        self.args().any(|a| matches!(a, Arg::Ints { .. }))
    }

    /// Whether some case makes a text.
    fn makes_text(&self) -> bool {
        self.args().any(|a| matches!(a, Arg::Text { .. }))
    }

    /// Whether some case makes its arguments.
    fn generates(&self) -> bool {
        self.makes_ints() || self.makes_text()
    }

    fn takes(&self, kind: Type) -> bool {
        self.p.params.iter().any(|p| p.kind == kind)
    }

    fn uses(&self, kind: Type) -> bool {
        self.p.result.kind == kind || self.takes(kind)
    }

    /// The parameters with the arguments of a call.
    fn pairs<'b>(&'b self, call: &'b Call<'b>) -> impl Iterator<Item = (&'b Param, &'b Arg<'b>)> {
        self.p.params.iter().zip(&call.args)
    }
}

/// The elements of a list, each in the words of a language, with this between them.
fn joined(list: &Json, one: impl Fn(&Json) -> String) -> String {
    let all: Vec<String> = list.items().iter().map(one).collect();
    all.join(", ")
}

/// A text of C and C++. Octal, so that no following letter is taken into the escape.
fn c_string(s: &str) -> String {
    let mut out = String::from("\"");
    for b in s.bytes() {
        match b {
            b'"' | b'\\' => out.extend(['\\', char::from(b)]),
            b'\n' => out.push_str("\\n"),
            0..0x20 | 0x7f.. => out.push_str(&format!("\\{b:03o}")),
            _ => out.push(char::from(b)),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests;

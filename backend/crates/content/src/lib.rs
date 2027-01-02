//! The courses, built in: `backend/exercises`, `problems`, `asm` and `design`, read and
//! parsed once. The files are part of the program, so a mistake in them is a mistake in
//! the program, and it says so loudly.

pub mod asm;
pub mod catalogue;
pub mod design;
pub mod exercises;
pub mod problems;

use include_dir::Dir;
use serde::de::DeserializeOwned;

/// A piece of JSON as it is written in its file.
pub use serde_json::value::RawValue;

fn text<'a>(dir: &'a Dir<'_>, path: &str) -> Option<&'a str> {
    let file = dir.get_file(path)?;
    Some(file.contents_utf8().expect("a text in UTF-8"))
}

fn must<'a>(dir: &'a Dir<'_>, path: &str) -> &'a str {
    text(dir, path).unwrap_or_else(|| panic!("{path} is missing"))
}

fn json<T: DeserializeOwned>(dir: &Dir<'_>, path: &str) -> T {
    serde_json::from_str(must(dir, path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

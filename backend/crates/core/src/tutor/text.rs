//! Small tools for texts of strangers.

use std::fmt::Write;

use serde::de::{Deserialize, DeserializeOwned, Deserializer};
use serde_json::Value;

use crate::kernel::{Kind, Result, refusal};

/// Cleans a text that has to be there.
pub(super) fn text(what: &str, s: &str, most: usize) -> Result<String> {
    let s = s.trim();
    let invalid = |msg: String| Err(refusal(Kind::Invalid, msg));
    if s.is_empty() {
        return invalid(format!("{what} is missing"));
    }
    if !valid(s) {
        return invalid(format!("{what} is not valid text"));
    }
    if s.chars().count() > most {
        return invalid(format!("{what} may have {most} characters at most"));
    }
    Ok(s.to_owned())
}

/// Whether the database takes it.
pub(super) fn valid(s: &str) -> bool {
    !s.contains('\0')
}

/// Makes one line of text of at most so many characters.
pub(super) fn label(s: &str, most: usize) -> String {
    let words = s.split(|c: char| c.is_whitespace() || c.is_control());
    let mut line = String::with_capacity(s.len());
    for w in words.filter(|w| !w.is_empty()) {
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(w);
    }
    if line.chars().count() > most {
        line = line.chars().take(most - 1).collect();
        line.push('…');
    }
    line
}

/// The first `most` bytes, without half a character at the end.
pub(super) fn head(s: &str, most: usize) -> &str {
    &s[..s.floor_char_boundary(most)]
}

/// The last `most` bytes, without half a character at the beginning.
pub(super) fn tail(s: &str, most: usize) -> &str {
    &s[s.ceil_char_boundary(s.len().saturating_sub(most))..]
}

/// Puts a text in quotes, always in the same way: a model may have it in its cache.
pub(super) fn quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x07' => out.push_str("\\a"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\x0b' => out.push_str("\\v"),
            c if printable(c) => out.push(c),
            c => {
                // Writing into a string does not fail.
                let _ = match u32::from(c) {
                    n @ (..0x20 | 0x7f) => write!(out, "\\x{n:02x}"),
                    n @ ..0x10000 => write!(out, "\\u{n:04x}"),
                    n => write!(out, "\\U{n:08x}"),
                };
            }
        }
    }
    out.push('"');
    out
}

/// Letters, marks, numbers, punctuation, symbols and the space.
fn printable(c: char) -> bool {
    // Behind a letter a mark counts as printable, in front of a text it does not.
    let pair = String::from_iter(['a', c]);
    pair.escape_debug().nth(1) == Some(c)
}

/// A number as short as it can be, large and small ones with an exponent.
pub(super) fn short_number(n: f64) -> String {
    let scientific = format!("{n:e}");
    match scientific.split_once('e') {
        Some((digits, exponent)) => match exponent.parse::<i32>() {
            Ok(e @ (..-4 | 6..)) => {
                let sign = if e < 0 { '-' } else { '+' };
                format!("{digits}e{sign}{:02}", e.abs())
            }
            _ => n.to_string(),
        },
        None => n.to_string(),
    }
}

/// Reads JSON that a model or an admin wrote: a key counts in any case, of two the last
/// one, and null is the same as nothing. None if it is no JSON or of another form.
pub(super) fn lenient<T: DeserializeOwned>(data: &str) -> Option<T> {
    let mut v: Value = serde_json::from_str(data).ok()?;
    tidy(&mut v);
    serde_json::from_value(v).ok()
}

fn tidy(v: &mut Value) {
    match v {
        Value::Array(list) => list.iter_mut().for_each(tidy),
        Value::Object(fields) => {
            let all = std::mem::take(fields).into_iter();
            for (key, mut value) in all.filter(|(_, value)| !value.is_null()) {
                tidy(&mut value);
                let key = match key.to_ascii_lowercase() {
                    k if k == "troubleline" => "troubleLine".into(),
                    k if k == "firstline" => "firstLine".into(),
                    k => k,
                };
                fields.insert(key, value);
            }
        }
        _ => {}
    }
}

/// Reads a list, also where the Go program wrote null for an empty one.
pub(super) fn list<'de, D, T>(d: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    let found = Option::<Vec<Option<T>>>::deserialize(d)?;
    let each = found.unwrap_or_default().into_iter();
    Ok(each.map(Option::unwrap_or_default).collect())
}

/// What is not written down.
pub(super) fn nothing<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

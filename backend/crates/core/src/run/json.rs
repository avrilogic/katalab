//! JSON as the harnesses and the judge need it: a number stays as it is written, and equal
//! values are equal text.

use std::collections::BTreeMap;

use serde::de::Error;
use serde_json::value::RawValue;

/// Deeper than this nobody's result is. Reading goes down by recursion, and what is read
/// may come from a learner's program.
const DEEPEST: usize = 128;

/// A JSON value with its numbers as text.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Json {
    #[default]
    Null,
    Bool(bool),
    Number(String),
    Text(String),
    List(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

impl Json {
    pub fn parse(text: &str) -> serde_json::Result<Json> {
        read(serde_json::from_str(text)?, DEEPEST)
    }

    /// The elements of a list; of anything else none.
    pub fn items(&self) -> &[Json] {
        match self {
            Json::List(all) => all,
            _ => &[],
        }
    }

    /// The text of a number; of anything else 0.
    pub fn number(&self) -> &str {
        match self {
            Json::Number(n) => n,
            _ => "0",
        }
    }

    /// A text; of anything else the empty one.
    pub fn text(&self) -> &str {
        match self {
            Json::Text(s) => s,
            _ => "",
        }
    }

    pub fn is_true(&self) -> bool {
        *self == Json::Bool(true)
    }

    /// Writes a value so that equal values are equal text. This is also what a learner
    /// reads.
    pub fn canonical(&self) -> String {
        match self {
            Json::Number(n) => match n.parse::<i64>() {
                Ok(i) => i.to_string(),
                Err(_) => n.clone(),
            },
            Json::List(all) => listed(all, Json::canonical),
            other => other.write(),
        }
    }

    /// The same, in an order that does not hang on the order of any list in it.
    pub fn in_any_order(&self) -> String {
        let Json::List(all) = self else {
            return self.canonical();
        };
        let mut parts: Vec<String> = all.iter().map(Json::in_any_order).collect();
        parts.sort_unstable();
        format!("[{}]", parts.join(","))
    }

    /// Writes a value as Go's encoding/json does.
    pub fn write(&self) -> String {
        match self {
            Json::Null => "null".to_owned(),
            Json::Bool(b) => b.to_string(),
            Json::Number(n) => n.clone(),
            Json::Text(s) => quoted(s),
            Json::List(all) => listed(all, Json::write),
            Json::Object(all) => {
                let pair = |(k, v): (&String, &Json)| format!("{}:{}", quoted(k), v.write());
                let pairs: Vec<String> = all.iter().map(pair).collect();
                format!("{{{}}}", pairs.join(","))
            }
        }
    }
}

fn listed(all: &[Json], one: fn(&Json) -> String) -> String {
    let parts: Vec<String> = all.iter().map(one).collect();
    format!("[{}]", parts.join(","))
}

fn read(raw: &RawValue, deeper: usize) -> serde_json::Result<Json> {
    let text = raw.get();
    let below = || {
        let too_deep = || serde_json::Error::custom("too deep");
        deeper.checked_sub(1).ok_or_else(too_deep)
    };
    Ok(match text.as_bytes().first() {
        Some(b'n') => Json::Null,
        Some(b't') => Json::Bool(true),
        Some(b'f') => Json::Bool(false),
        Some(b'"') => Json::Text(serde_json::from_str(text)?),
        Some(b'[') => {
            let all: Vec<&RawValue> = serde_json::from_str(text)?;
            let below = below()?;
            let all = all.into_iter().map(|v| read(v, below));
            Json::List(all.collect::<Result<_, _>>()?)
        }
        Some(b'{') => {
            let all: BTreeMap<String, &RawValue> = serde_json::from_str(text)?;
            let below = below()?;
            let all = all.into_iter().map(|(k, v)| Ok((k, read(v, below)?)));
            Json::Object(all.collect::<serde_json::Result<_>>()?)
        }
        _ => Json::Number(text.to_owned()),
    })
}

/// A JSON text as Go writes it, which also escapes what means something in HTML.
pub(super) fn quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' | '>' | '&' | '\0'..' ' | '\u{2028}' | '\u{2029}' => {
                out.push_str(&format!("\\u{:04x}", u32::from(c)));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_stay_and_texts_are_written_as_go_does() {
        for (text, canonical) in [
            ("[ 1, -0,3.0 ,1e5]", "[1,0,3.0,1e5]"),
            ("92233720368547758070", "92233720368547758070"),
            (
                r#""a<b>&\"\\\u0007\b\n\u2028é""#,
                r#""a\u003cb\u003e\u0026\"\\\u0007\b\n\u2028é""#,
            ),
            (
                r#"{"b":[1, null], "a":{"x":true}}"#,
                r#"{"a":{"x":true},"b":[1,null]}"#,
            ),
        ] {
            assert_eq!(Json::parse(text).unwrap().canonical(), canonical);
        }
        for wrong in ["", "x", "[1", "1 2", "NaN", "01"] {
            assert!(Json::parse(wrong).is_err(), "{wrong}");
        }
    }

    /// It came from a learner's program.
    #[test]
    fn a_deep_one_is_none() {
        let deep = |n: usize| "[".repeat(n) + &"]".repeat(n);
        assert!(Json::parse(&deep(100)).is_ok());
        assert!(Json::parse(&deep(100_000)).is_err());
    }
}

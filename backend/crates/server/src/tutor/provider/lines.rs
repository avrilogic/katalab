//! Reads what a provider streams: line after line, and the JSON in them.

use std::borrow::Cow;

use reqwest::Response;
use serde_json::Value;
use tokio::time::Instant;

use katalab_core::kernel::{Result, fault};

use super::{reason, within};

/// The lines of an answer.
pub struct Lines {
    response: Response,
    until: Instant,
    /// No line is longer.
    most: usize,
    kept: Vec<u8>,
    /// How much of `kept` has no end of a line.
    seen: usize,
    /// How it ended: an empty text is well.
    ended: Option<String>,
}

impl Lines {
    pub fn new(response: Response, until: Instant, most: usize) -> Lines {
        Lines {
            response,
            until,
            most,
            kept: Vec::new(),
            seen: 0,
            ended: None,
        }
    }

    /// The next line without its end; `None` after the last one. What is no UTF-8 in it is
    /// replaced.
    pub async fn next(&mut self) -> Result<Option<String>> {
        loop {
            let found = self.kept[self.seen..].iter().position(|b| *b == b'\n');
            if let Some(i) = found {
                let line: Vec<u8> = self.kept.drain(..=self.seen + i).collect();
                self.seen = 0;
                return Ok(Some(text(&line)));
            }
            self.seen = self.kept.len();
            if let Some(why) = &self.ended {
                if !self.kept.is_empty() {
                    self.seen = 0;
                    return Ok(Some(text(&std::mem::take(&mut self.kept))));
                }
                return match why.is_empty() {
                    true => Ok(None),
                    false => Err(fault(why.clone())),
                };
            }
            if self.kept.len() >= self.most {
                return Err(fault("a line of the answer is too long"));
            }
            match within(self.until, self.response.chunk()).await? {
                Ok(Some(more)) => self.kept.extend_from_slice(&more),
                Ok(None) => self.ended = Some(String::new()),
                Err(e) => self.ended = Some(reason(&e)),
            }
        }
    }
}

fn text(line: &[u8]) -> String {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    String::from_utf8_lossy(line).into_owned()
}

/// Parses JSON. Some servers cut an emoji between two messages: each half becomes the sign
/// for an unknown character.
pub fn parse(data: &str) -> serde_json::Result<Value> {
    serde_json::from_str(data).or_else(|e| match mend(data) {
        Cow::Owned(mended) => serde_json::from_str(&mended),
        Cow::Borrowed(_) => Err(e),
    })
}

/// Replaces halves of characters (`\ud83d` without its `\ude00`).
fn mend(data: &str) -> Cow<'_, str> {
    let unit = |at: usize| -> Option<u32> {
        let hex = data.get(at..at + 6)?.strip_prefix("\\u")?;
        u32::from_str_radix(hex, 16).ok()
    };
    let mut out = String::new();
    let (mut done, mut at) = (0, 0);
    while let Some(i) = data[at..].find('\\') {
        at += i;
        let next = match unit(at) {
            Some(0xD800..=0xDBFF) if matches!(unit(at + 6), Some(0xDC00..=0xDFFF)) => at + 12,
            Some(0xD800..=0xDFFF) => {
                out.push_str(&data[done..at]);
                out.push_str("\\ufffd");
                done = at + 6;
                at + 6
            }
            // A backslash and what it stands before, which may be another one.
            _ => at + 1 + data[at + 1..].chars().next().map_or(0, char::len_utf8),
        };
        at = next;
    }
    if done == 0 {
        return Cow::Borrowed(data);
    }
    out.push_str(&data[done..]);
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_an_emoji() {
        for (data, want) in [
            (r#""a \ud83d\ude00 b""#, "a 😀 b"),
            (r#""a \ud83d""#, "a \u{fffd}"),
            (r#""\ude00 \ud83d\n""#, "\u{fffd} \u{fffd}\n"),
            (r#""\ud83d \\ud83d ü""#, "\u{fffd} \\ud83d ü"),
        ] {
            assert_eq!(parse(data).unwrap(), want, "{data}");
        }
        assert!(parse(r#"{"a":"#).is_err() && parse("\"\\").is_err() && parse("\\ü").is_err());
    }
}

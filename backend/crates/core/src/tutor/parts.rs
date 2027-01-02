//! What an answer holds besides its words.

use serde::{Deserialize, Serialize};

use super::text::{list, nothing, valid};
use super::*;

/// What an answer holds besides its words. A model writes it as fenced blocks; `parse`
/// takes them out, checks them and keeps only what is of a known kind and size. Nothing
/// here is ever code of the page.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Parts {
    #[serde(skip_serializing_if = "nothing")]
    pub change: Option<Change>,
    #[serde(deserialize_with = "list", skip_serializing_if = "nothing")]
    pub pictures: Vec<Picture>,
    /// There was a change that did not fit the code.
    #[serde(skip_serializing_if = "nothing")]
    pub change_lost: bool,
    /// Review of a design (spec 010).
    #[serde(skip_serializing_if = "nothing")]
    pub review: Option<Review>,
    /// A review was asked for, but the answer had none in a usable form.
    #[serde(skip_serializing_if = "nothing")]
    pub review_lost: bool,
    /// A changed diagram the model suggests for a design task.
    #[serde(skip_serializing_if = "nothing")]
    pub diagram: Option<Diagram>,
}

/// How the run of a change went.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Check {
    Passed,
    Failed,
}

impl Check {
    pub fn as_str(self) -> &'static str {
        match self {
            Check::Passed => "passed",
            Check::Failed => "failed",
        }
    }
}

/// A change of the learner's code, from top to bottom.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Change {
    #[serde(deserialize_with = "list")]
    pub edits: Vec<Edit>,
    /// None: it could not be run.
    #[serde(skip_serializing_if = "nothing")]
    pub check: Option<Check>,
}

/// Replaces the lines from `first` on that are `old` by `new`. Without `old` the new lines
/// stand in front of `first`. `before` and `after` are the lines around.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Edit {
    /// From 1.
    pub first: usize,
    #[serde(deserialize_with = "list", skip_serializing_if = "nothing")]
    pub old: Vec<String>,
    #[serde(deserialize_with = "list", skip_serializing_if = "nothing")]
    pub new: Vec<String>,
    #[serde(skip_serializing_if = "nothing")]
    pub before: String,
    #[serde(skip_serializing_if = "nothing")]
    pub after: String,
}

const MAX_PICTURES: usize = 2;
const MAX_EDITS: usize = 12;

/// What the page means by white space at the beginning of a fence.
fn blank(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0c')
}

fn fence(line: &str) -> Option<&str> {
    let behind = line.trim_start_matches(blank).strip_prefix("```")?;
    Some(behind.trim_start_matches(blank))
}

/// Whether a block begins here: its kind, and what stands behind it.
fn opens(line: &str) -> Option<(&str, &str)> {
    let head = fence(line)?;
    let kinds = ["change", "insert", "picture", "review", "diagram"];
    let rest = kinds.iter().find_map(|k| head.strip_prefix(k))?;
    if rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    Some((&head[..head.len() - rest.len()], rest.trim()))
}

fn closes(line: &str) -> bool {
    fence(line) == Some("")
}

/// Takes up to five digits from the beginning; none if there are more or none.
fn digits(s: &str) -> Option<(usize, &str)> {
    let rest = s.trim_start_matches(|c: char| c.is_ascii_digit());
    let n = &s[..s.len() - rest.len()];
    if n.len() > 5 {
        return None;
    }
    Some((n.parse().ok()?, rest))
}

/// Understands "5", "5-7" and "lines 5-7".
fn span(s: &str) -> Option<(usize, Option<usize>)> {
    let word = s.strip_prefix("lines").or_else(|| s.strip_prefix("line"));
    let s = match word {
        Some(rest) if rest.starts_with(blank) => rest.trim_start_matches(blank),
        Some(_) => return None,
        None => s,
    };
    let (first, rest) = digits(s)?;
    if rest.is_empty() {
        return Some((first, None));
    }
    let rest = rest.trim_start_matches(blank).strip_prefix('-')?;
    match digits(rest.trim_start_matches(blank))? {
        (last, "") => Some((first, Some(last))),
        _ => None,
    }
}

/// The line without its number; none if it has none.
fn unnumbered(line: &str) -> Option<&str> {
    let line = line.trim_start_matches(blank);
    let rest = line.trim_start_matches(|c: char| c.is_ascii_digit());
    if rest.len() == line.len() {
        return None;
    }
    let rest = rest.strip_prefix('|')?;
    Some(rest.strip_prefix(' ').unwrap_or(rest))
}

/// Takes the blocks out of an answer to a question about `source`. What the function may
/// not do is dropped. `saved` are the finished pictures the model could choose from; the
/// last result are those it took. `d` is set for a design task.
pub(super) fn parse(
    answer: &str,
    source: &str,
    f: &Function,
    saved: &[Offered],
    d: Option<&Design>,
) -> (String, Parts, Vec<Offered>) {
    let mut parts = Parts::default();
    let mut used = Vec::new();
    let mut words: Vec<&str> = Vec::new();
    let mut edits = Vec::new();
    let mut broken = false;
    let lines: Vec<&str> = source.split('\n').collect();
    let answer = answer.replace("\r\n", "\n");
    let all: Vec<&str> = answer.split('\n').collect();
    let mut rest = all.as_slice();
    while let [line, behind @ ..] = rest {
        rest = behind;
        let Some((kind, place)) = opens(line) else {
            words.push(line);
            continue;
        };
        let Some(end) = rest.iter().position(|l| closes(l)) else {
            // Cut off in the middle.
            broken = broken || kind != "picture";
            break;
        };
        let body = &rest[..end];
        rest = &rest[end + 1..];
        match (kind, d) {
            ("review", Some(d)) if f.place == Place::Review && parts.review.is_none() => {
                parts.review = read_review(&body.join("\n"), d);
            }
            ("diagram", Some(d))
                if matches!(f.place, Place::Review | Place::Question)
                    && parts.diagram.is_none() =>
            {
                parts.diagram = read_diagram(&body.join("\n"), d);
            }
            // Code and pictures belong to exercises with code.
            ("review" | "diagram", _) | (_, Some(_)) => {}
            ("picture", None) => {
                if !f.may_draw || parts.pictures.len() == MAX_PICTURES {
                    continue;
                }
                if let Some((p, took)) = read_picture(&body.join("\n"), &lines, saved) {
                    parts.pictures.push(p);
                    used.extend(took.cloned());
                }
            }
            (verb, None) => match read_edit(verb, place, body, &lines) {
                Some(e) => edits.push(e),
                None => broken = true,
            },
        }
    }
    parts.review_lost = d.is_some() && f.place == Place::Review && parts.review.is_none();
    if f.may_change && (broken || !edits.is_empty()) {
        parts.change = new_change(edits, &lines).filter(|_| !broken);
        parts.change_lost = parts.change.is_none();
    }
    (words.join("\n").trim().to_owned(), parts, used)
}

/// Understands "change 5-7" and "insert 5", which stands behind line 5.
fn read_edit(verb: &str, place: &str, body: &[&str], lines: &[&str]) -> Option<Edit> {
    let (mut first, until) = span(place)?;
    let mut last = until.unwrap_or(first);
    if verb == "insert" {
        if until.is_some() || first > lines.len() {
            return None;
        }
        last = first;
        first += 1;
    } else if first < 1 || last < first || last > lines.len() {
        return None;
    }
    // Some models copy the numbers along.
    let bare: Option<Vec<&str>> = body.iter().map(|l| unnumbered(l)).collect();
    let new = bare.as_deref().unwrap_or(body);
    let owned = |list: &[&str]| list.iter().map(|l| (*l).to_owned()).collect();
    let around = |i: Option<usize>| i.and_then(|i| lines.get(i)).copied().unwrap_or_default();
    Some(Edit {
        first,
        old: owned(&lines[first - 1..last]),
        new: owned(new),
        before: around(first.checked_sub(2)).to_owned(),
        after: around(Some(last)).to_owned(),
    })
}

/// Puts edits in order. They must not overlap, and must do something.
fn new_change(mut edits: Vec<Edit>, lines: &[&str]) -> Option<Change> {
    edits.retain(|e| e.old != e.new);
    if !(1..=MAX_EDITS).contains(&edits.len()) {
        return None;
    }
    // New lines in front of a line come before the change of that line.
    edits.sort_by_key(|e| (e.first, e.old.len().min(1)));
    for pair in edits.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if b.first < a.end() || b.old.is_empty() && b.first == a.first {
            return None;
        }
    }
    let c = Change { edits, check: None };
    let after = c.apply(lines);
    let fits = after.len() <= MAX_SOURCE && valid(&after) && !after.trim().is_empty();
    fits.then_some(c)
}

impl Edit {
    /// The first line behind it.
    fn end(&self) -> usize {
        self.first + self.old.len()
    }
}

impl Change {
    /// The code with the change.
    pub(super) fn apply(&self, lines: &[&str]) -> String {
        let mut out: Vec<&str> = Vec::new();
        let mut at = 1;
        for e in &self.edits {
            out.extend(&lines[at - 1..e.first - 1]);
            out.extend(e.new.iter().map(String::as_str));
            at = e.end();
        }
        out.extend(&lines[at - 1..]);
        out.join("\n")
    }
}

/// How a model adds a change; only for functions that may.
pub(super) const CHANGE_RULES: &str = r#"

Changing the code
The learner has asked to see the change. This is the one exception to the rule about the repaired code. Make the smallest change that repairs the first problem; if the exercise then still fails for the same reason, repair that too. Keep the learner's names and style and do what the comments of the exercise ask for.
First say in one to three sentences what you change and why. Then write each changed place as a block. To replace lines 5 to 7:
```change 5-7
the new lines, with their indentation
```
To add lines behind line 5 (0 for the very beginning):
```insert 5
the new lines
```
The numbers are those of code_now as it is now, also if there are several blocks. Write no line numbers into a block, and leave everything else as it is. The learner sees a comparison and decides whether to take it over."#;

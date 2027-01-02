//! Pictures of an answer: what they hold, and how they are read and checked.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use super::text::{label, lenient, list, nothing, valid};
use super::*;

/// A picture is one of its kinds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Picture {
    pub title: String,
    #[serde(skip_serializing_if = "nothing")]
    pub memory: Option<Memory>,
    #[serde(skip_serializing_if = "nothing")]
    pub lives: Option<Lives>,
    #[serde(skip_serializing_if = "nothing")]
    pub page: Option<Page>,
    #[serde(skip_serializing_if = "nothing")]
    pub bytes: Option<Bytes>,
    #[serde(skip_serializing_if = "nothing")]
    pub sequence: Option<Sequence>,
    #[serde(skip_serializing_if = "nothing")]
    pub flow: Option<Flow>,
    /// It comes from the catalogue.
    #[serde(skip_serializing_if = "nothing")]
    pub saved: bool,
}

/// Stack and heap, step by step.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    #[serde(deserialize_with = "list")]
    pub steps: Vec<MemoryStep>,
}

/// The memory after a line has run.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MemoryStep {
    pub line: i64,
    pub text: String,
    #[serde(deserialize_with = "list")]
    pub stack: Vec<Frame>,
    #[serde(deserialize_with = "list")]
    pub heap: Vec<Block>,
}

/// The part of the stack a function has.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Frame {
    pub name: String,
    #[serde(deserialize_with = "list")]
    pub variables: Vec<Variable>,
}

/// Has a value, or an address: `to` is the id of a block on the heap, the name of another
/// variable ("n", or "main.n" if there are several), or [`GONE`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Variable {
    pub name: String,
    pub value: String,
    pub to: String,
    pub moved: bool,
    /// This and `row` are those of the variable that `to` names, from 1; 0 if it names
    /// none.
    #[serde(skip_serializing_if = "nothing")]
    pub frame: i64,
    #[serde(skip_serializing_if = "nothing")]
    pub row: i64,
}

/// Where an address leads whose target is no longer there.
pub const GONE: &str = "gone";

/// A block on the heap; `state` is "live", "freed" or "lost".
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Block {
    pub id: String,
    #[serde(deserialize_with = "list")]
    pub cells: Vec<String>,
    pub state: String,
}

/// Shows from which line to which line values live.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Lives {
    /// The number of `code[0]`. The code is taken from the learner's, never from the
    /// model.
    pub first_line: i64,
    #[serde(deserialize_with = "list")]
    pub code: Vec<String>,
    #[serde(deserialize_with = "list")]
    pub values: Vec<Life>,
    pub trouble_line: i64,
    pub trouble: String,
}

/// The life of one value.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Life {
    pub name: String,
    pub first: i64,
    pub last: i64,
    pub borrows: String,
}

/// A page of KataLab that explains something already.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    pub id: String,
    pub href: String,
    #[serde(skip_serializing_if = "nothing")]
    pub title: String,
    #[serde(skip_serializing_if = "nothing")]
    pub about: String,
}

/// The explainers, in states worth showing. A test of the web app compares them with what
/// is there.
pub(super) static PAGES: LazyLock<Vec<Page>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("pages.json")).expect("pages.json is part of the program")
});

/// A picture as a model writes it, and as an admin edits it.
#[derive(Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct PictureData {
    kind: String,
    #[serde(skip_serializing_if = "nothing")]
    title: String,
    /// This and `picture` name one that is there already.
    #[serde(skip_serializing_if = "nothing")]
    page: String,
    #[serde(skip_serializing_if = "nothing")]
    picture: String,

    #[serde(deserialize_with = "list", skip_serializing_if = "nothing")]
    steps: Vec<MemoryStep>,

    #[serde(deserialize_with = "list", skip_serializing_if = "nothing")]
    values: Vec<Life>,
    #[serde(skip_serializing_if = "nothing")]
    trouble_line: i64,
    #[serde(skip_serializing_if = "nothing")]
    trouble: String,
    /// This and `code` are the code beside the lives. A model's is ignored, the learner's
    /// counts.
    #[serde(skip_serializing_if = "nothing")]
    first_line: i64,
    #[serde(deserialize_with = "list", skip_serializing_if = "nothing")]
    code: Vec<String>,

    #[serde(deserialize_with = "list", skip_serializing_if = "nothing")]
    rows: Vec<ByteRow>,
    #[serde(skip_serializing_if = "nothing")]
    note: String,

    #[serde(deserialize_with = "list", skip_serializing_if = "nothing")]
    parties: Vec<String>,
    #[serde(deserialize_with = "list", skip_serializing_if = "nothing")]
    messages: Vec<Signal>,

    #[serde(deserialize_with = "list", skip_serializing_if = "nothing")]
    nodes: Vec<Node>,
    #[serde(deserialize_with = "list", skip_serializing_if = "nothing")]
    edges: Vec<Edge>,
}

/// In bytes.
const MAX_DATA: usize = 16 << 10;

fn read(data: &str) -> Option<PictureData> {
    if data.len() > MAX_DATA || !valid(data) {
        return None;
    }
    lenient(data)
}

/// Reads the data of a model about the learner's code. The second result is the finished
/// picture it took.
pub(super) fn read_picture<'a>(
    data: &str,
    lines: &[&str],
    saved: &'a [Offered],
) -> Option<(Picture, Option<&'a Offered>)> {
    let given = read(data)?;
    if given.kind == "saved" {
        let took = saved.iter().find(|o| o.id == given.picture)?;
        let p = Picture {
            saved: true,
            ..took.picture.clone()
        };
        return Some((p, Some(took)));
    }
    Some((given.picture(lines)?, None))
}

/// Reads a picture of the catalogue, which brings its code along.
pub(super) fn read_data(data: &str) -> Option<Picture> {
    let given = read(data)?;
    let first = usize::try_from(given.first_line).ok()?;
    if first > 99_999 {
        return None;
    }
    // The code at its place, with nothing in front of it.
    let code = given.code.clone();
    let mut lines = vec![""; first.saturating_sub(1)];
    lines.extend(code.iter().map(String::as_str));
    given.picture(&lines)
}

impl PictureData {
    /// Checks the data and makes a picture of it.
    fn picture(self, lines: &[&str]) -> Option<Picture> {
        let mut p = Picture {
            title: label(&self.title, 80),
            ..Picture::default()
        };
        let fits = match self.kind.as_str() {
            "page" => {
                let page = PAGES.iter().find(|g| g.id == self.page)?;
                p.title.clone_from(&page.title);
                p.page = Some(Page {
                    id: page.id.clone(),
                    href: page.href.clone(),
                    ..Page::default()
                });
                return Some(p);
            }
            "memory" => {
                let memory = p.memory.insert(Memory { steps: self.steps });
                memory.check(lines.len())
            }
            "lives" => {
                let lives = p.lives.insert(Lives {
                    values: self.values,
                    trouble_line: self.trouble_line,
                    trouble: label(&self.trouble, 160),
                    ..Lives::default()
                });
                lives.check(lines)
            }
            "bytes" => {
                let bytes = p.bytes.insert(Bytes {
                    rows: self.rows,
                    note: self.note,
                });
                bytes.check()
            }
            "sequence" => {
                let sequence = p.sequence.insert(Sequence {
                    parties: self.parties,
                    messages: self.messages,
                });
                sequence.check()
            }
            "flow" => {
                let flow = p.flow.insert(Flow {
                    nodes: self.nodes,
                    edges: self.edges,
                });
                flow.check()
            }
            _ => false,
        };
        (fits && !p.title.is_empty()).then_some(p)
    }
}

impl Picture {
    /// The picture in the form that a model writes, as JSON for an admin.
    pub fn data(&self) -> String {
        let mut d = PictureData {
            title: self.title.clone(),
            ..PictureData::default()
        };
        if let Some(memory) = &self.memory {
            d.kind = "memory".into();
            d.steps.clone_from(&memory.steps);
        } else if let Some(lives) = &self.lives {
            d.kind = "lives".into();
            d.values.clone_from(&lives.values);
            d.trouble_line = lives.trouble_line;
            d.trouble.clone_from(&lives.trouble);
            d.first_line = lives.first_line;
            d.code.clone_from(&lives.code);
        } else if let Some(bytes) = &self.bytes {
            d.kind = "bytes".into();
            d.rows.clone_from(&bytes.rows);
            d.note.clone_from(&bytes.note);
        } else if let Some(sequence) = &self.sequence {
            d.kind = "sequence".into();
            d.parties.clone_from(&sequence.parties);
            d.messages.clone_from(&sequence.messages);
        } else if let Some(flow) = &self.flow {
            d.kind = "flow".into();
            d.nodes.clone_from(&flow.nodes);
            d.edges.clone_from(&flow.edges);
        } else if let Some(page) = &self.page {
            d.kind = "page".into();
            d.page.clone_from(&page.id);
        }
        // Into memory, and all of it can be written.
        serde_json::to_string_pretty(&d).unwrap_or_default()
    }

    /// Fit for other code than the one it was made for: its line numbers would lead to
    /// the wrong places there.
    pub(super) fn alone(mut self) -> Picture {
        let steps = self.memory.iter_mut().flat_map(|m| &mut m.steps);
        steps.for_each(|s| s.line = 0);
        self
    }
}

/// Whether a number is that of one of so many lines; the index of the line.
fn index(line: i64, lines: usize) -> Option<usize> {
    let i = usize::try_from(line).ok()?.checked_sub(1)?;
    (i < lines).then_some(i)
}

impl Memory {
    fn check(&mut self, lines: usize) -> bool {
        if !(1..=8).contains(&self.steps.len()) {
            return false;
        }
        for s in &mut self.steps {
            s.text = label(&s.text, 240);
            let line = s.line == 0 || index(s.line, lines).is_some();
            if s.text.is_empty() || !line || s.stack.len() > 4 || s.heap.len() > 4 {
                return false;
            }
            let mut blocks: Vec<String> = Vec::new();
            for b in &mut s.heap {
                b.id = label(&b.id, 20);
                if b.id.is_empty()
                    || b.id == GONE
                    || blocks.contains(&b.id)
                    || !(1..=8).contains(&b.cells.len())
                    || !["live", "freed", "lost"].contains(&b.state.as_str())
                {
                    return false;
                }
                blocks.push(b.id.clone());
                for c in &mut b.cells {
                    *c = label(c, 12);
                }
            }
            for f in &mut s.stack {
                f.name = label(&f.name, 30);
                if f.name.is_empty() || f.variables.len() > 6 {
                    return false;
                }
                for v in &mut f.variables {
                    v.name = label(&v.name, 20);
                    v.value = label(&v.value, 30);
                    if v.name.is_empty() {
                        return false;
                    }
                }
            }
            s.lead(&blocks);
        }
        true
    }
}

impl MemoryStep {
    /// Finds where every address of a step leads to. Two variables may have one name: in
    /// Rust the second hides the first. An address to something that the step does not
    /// show stays an address without a ribbon.
    fn lead(&mut self, blocks: &[String]) {
        // Every variable by its place, its name and its name with the function.
        let mut all = Vec::new();
        for (k, f) in self.stack.iter().enumerate() {
            for (l, v) in f.variables.iter().enumerate() {
                all.push((k, l, v.name.clone(), format!("{}.{}", f.name, v.name)));
            }
        }
        for (i, f) in self.stack.iter_mut().enumerate() {
            for (j, v) in f.variables.iter_mut().enumerate() {
                (v.frame, v.row) = (0, 0);
                if v.to.is_empty() || v.to == GONE || blocks.contains(&v.to) {
                    continue;
                }
                let target = all.iter().find(|(k, l, name, whole)| {
                    (*k, *l) != (i, j) && (v.to == *name || v.to == *whole)
                });
                if let Some((k, l, ..)) = target {
                    (v.frame, v.row) = (*k as i64 + 1, *l as i64 + 1);
                } else {
                    v.to.clear();
                    if v.value.is_empty() {
                        v.value = "address".into();
                    }
                }
            }
        }
    }
}

impl Lives {
    fn check(&mut self, lines: &[&str]) -> bool {
        if !(1..=5).contains(&self.values.len()) {
            return false;
        }
        // As indices into the lines.
        let (mut first, mut last) = (lines.len(), 0);
        let mut names: Vec<&str> = Vec::new();
        for v in &mut self.values {
            v.name = label(&v.name, 14);
            v.borrows = label(&v.borrows, 14);
            if v.name.is_empty() || names.contains(&v.name.as_str()) || v.last < v.first {
                return false;
            }
            let (Some(from), Some(to)) = (index(v.first, lines.len()), index(v.last, lines.len()))
            else {
                return false;
            };
            names.push(&v.name);
            (first, last) = (first.min(from), last.max(to));
        }
        let known = |name: &str| self.values.iter().any(|v| v.name == name);
        let real = |v: &Life| v.borrows != v.name && known(&v.borrows);
        if !self.values.iter().all(|v| v.borrows.is_empty() || real(v)) {
            return false;
        }
        if self.trouble_line != 0 {
            let Some(at) = index(self.trouble_line, lines.len()) else {
                return false;
            };
            if self.trouble.is_empty() {
                return false;
            }
            (first, last) = (first.min(at), last.max(at));
        }
        if last - first >= 40 {
            return false;
        }
        self.first_line = first as i64 + 1;
        self.code = lines[first..=last].iter().map(|l| (*l).into()).collect();
        true
    }
}

/// How a model adds a picture, up to the list of pages.
const DRAW_BEFORE: &str = r#"

Pictures
One picture may stand at the end of an answer. Add one if the question is about who owns what, where an address leads, how long something lives, what is in memory, who does what when, or which way a program takes: there it explains better than words. Everything else needs none, above all mistakes of writing. It is a fenced block with JSON, nothing else. Text in it is plain text in the language of your answer. The kinds:

1. A page of KataLab that shows exactly this. Take it if one fits:
```picture
{"kind":"page","page":"ownership-moved"}
```
The pages:
"#;

/// How a model adds a picture, behind the list of pages.
const DRAW_BEHIND: &str = r#"
2. Stack and heap step by step, with the names and values of the learner's code. 2 to 6 steps; each shows the memory after the line has run:
```picture
{"kind":"memory","title":"Who owns the list?","steps":[{"line":2,"text":"a owns the list on the heap.","stack":[{"name":"main","variables":[{"name":"a","to":"list"},{"name":"n","value":"3"}]}],"heap":[{"id":"list","cells":["1","2","3"],"state":"live"}]},{"line":3,"text":"b is the owner now. The memory stays where it is.","stack":[{"name":"main","variables":[{"name":"a","value":"moved","moved":true},{"name":"b","to":"list"},{"name":"n","value":"3"}]}],"heap":[{"id":"list","cells":["1","2","3"],"state":"live"}]}]}
```
A variable has a value, or "to" with the id of a block on the heap, or "to" with the name of another variable if it holds the address of that one ("to":"n", or "to":"main.n" if several have this name), or "to":"gone" if its address leads nowhere any more. A pointer that is NULL has the value "NULL". The state of a block is "live", "freed" or "lost" (nobody knows its address). At most 4 functions, 6 variables each, 4 blocks, 8 cells each.

3. The lives of values beside the learner's code, from the line where each begins to the line of its end or last use:
```picture
{"kind":"lives","title":"r outlives x","values":[{"name":"x","first":4,"last":6},{"name":"r","first":2,"last":8,"borrows":"x"}],"troubleLine":8,"trouble":"x is gone here"}
```
"borrows" names another value of the picture. At most 5 values within 40 lines. "troubleLine" and "trouble" only if something goes wrong.

4. Bytes next to each other, for strings, arrays, structs, unions and numbers. "of" is the field or element a byte belongs to; without it nobody uses the byte:
```picture
{"kind":"bytes","title":"Where is the room in this struct?","rows":[{"label":"struct s","cells":[{"text":"a","of":"a"},{"text":""},{"text":""},{"text":""},{"text":"b","of":"b"},{"text":"","of":"b"},{"text":"","of":"b"},{"text":"","of":"b"}]}],"note":"b has to begin at a multiple of 4."}
```
At most 4 rows with 32 cells each, 6 characters in a cell.

5. Who does what when, for threads, calls and messages. From and to the same: somebody does this alone. "bad" is where it goes wrong:
```picture
{"kind":"sequence","title":"Who waits for whom?","parties":["main","worker"],"messages":[{"from":"main","to":"worker","text":"spawn"},{"from":"worker","to":"worker","text":"counts"},{"from":"worker","to":"main","text":"join returns"}]}
```
2 to 4 parties, at most 12 messages.

6. Which way a program takes. The first node is the beginning, "choice" is a question:
```picture
{"kind":"flow","title":"When does the loop end?","nodes":[{"id":"test","text":"i < 3?","choice":true},{"id":"body","text":"print i, then i + 1"},{"id":"end","text":"go on behind the loop"}],"edges":[{"from":"test","to":"body","text":"yes"},{"from":"body","to":"test"},{"from":"test","to":"end","text":"no"}]}
```
At most 9 nodes and 14 edges; keep the texts short."#;

/// How a model adds a picture; only for functions that may.
pub(super) static DRAW_RULES: LazyLock<String> = LazyLock::new(|| {
    let pages = PAGES.iter().map(|p| format!("- {}: {}\n", p.id, p.about));
    format!("{DRAW_BEFORE}{}{DRAW_BEHIND}", pages.collect::<String>())
});

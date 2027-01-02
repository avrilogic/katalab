//! Three kinds of pictures: bytes, sequences and flows.

use serde::{Deserialize, Serialize};

use super::text::{label, list, nothing};

/// Shows what lies next to each other in memory.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bytes {
    #[serde(deserialize_with = "list")]
    pub rows: Vec<ByteRow>,
    #[serde(skip_serializing_if = "nothing")]
    pub note: String,
}

/// A piece of memory with a name.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ByteRow {
    pub label: String,
    #[serde(deserialize_with = "list")]
    pub cells: Vec<ByteCell>,
}

/// Belongs to the field `of`; without one it is empty.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ByteCell {
    pub text: String,
    #[serde(skip_serializing_if = "nothing")]
    pub of: String,
}

impl Bytes {
    pub(super) fn check(&mut self) -> bool {
        self.note = label(&self.note, 200);
        if !(1..=4).contains(&self.rows.len()) {
            return false;
        }
        for r in &mut self.rows {
            r.label = label(&r.label, 40);
            if !(1..=32).contains(&r.cells.len()) {
                return false;
            }
            for c in &mut r.cells {
                c.text = label(&c.text, 6);
                c.of = label(&c.of, 16);
            }
        }
        true
    }
}

/// Shows who tells whom what, from top to bottom.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sequence {
    #[serde(deserialize_with = "list")]
    pub parties: Vec<String>,
    #[serde(deserialize_with = "list")]
    pub messages: Vec<Signal>,
}

/// Goes from one party to another, or is something one does alone. `bad` is where it goes
/// wrong.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Signal {
    pub from: String,
    pub to: String,
    pub text: String,
    #[serde(skip_serializing_if = "nothing")]
    pub bad: bool,
}

impl Sequence {
    pub(super) fn check(&mut self) -> bool {
        if !(2..=4).contains(&self.parties.len()) || !(1..=12).contains(&self.messages.len()) {
            return false;
        }
        for i in 0..self.parties.len() {
            self.parties[i] = label(&self.parties[i], 18);
            if self.parties[i].is_empty() || self.parties[..i].contains(&self.parties[i]) {
                return false;
            }
        }
        for m in &mut self.messages {
            m.from = label(&m.from, 18);
            m.to = label(&m.to, 18);
            m.text = label(&m.text, 80);
            if m.to.is_empty() {
                m.to.clone_from(&m.from);
            }
            let known = |name| self.parties.contains(name);
            if m.text.is_empty() || !known(&m.from) || !known(&m.to) {
                return false;
            }
        }
        true
    }
}

/// Shows steps and where they lead. It begins with the first node.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Flow {
    #[serde(deserialize_with = "list")]
    pub nodes: Vec<Node>,
    #[serde(deserialize_with = "list")]
    pub edges: Vec<Edge>,
}

/// A step, or a question if it is a `choice`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Node {
    pub id: String,
    pub text: String,
    #[serde(skip_serializing_if = "nothing")]
    pub choice: bool,
}

/// Leads from one node to another.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Edge {
    pub from: String,
    pub to: String,
    #[serde(skip_serializing_if = "nothing")]
    pub text: String,
}

impl Flow {
    pub(super) fn check(&mut self) -> bool {
        if !(2..=9).contains(&self.nodes.len()) || !(1..=14).contains(&self.edges.len()) {
            return false;
        }
        let mut ids: Vec<&str> = Vec::new();
        for n in &mut self.nodes {
            n.id = label(&n.id, 20);
            n.text = label(&n.text, 60);
            if n.id.is_empty() || n.text.is_empty() || ids.contains(&n.id.as_str()) {
                return false;
            }
            ids.push(&n.id);
        }
        for e in &mut self.edges {
            e.from = label(&e.from, 20);
            e.to = label(&e.to, 20);
            e.text = label(&e.text, 24);
            if !ids.contains(&e.from.as_str()) || !ids.contains(&e.to.as_str()) {
                return false;
            }
        }
        true
    }
}

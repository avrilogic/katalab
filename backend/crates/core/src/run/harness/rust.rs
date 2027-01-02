//! The harness in Rust.

use super::{Arg, Json, Program, Type, joined};

const MAKE: &str = "fn katalab_next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
#[allow(dead_code)]
fn katalab_ints(n: usize, lo: i64, hi: i64, mut seed: u64) -> Vec<i64> {
    let span = (hi - lo + 1) as u64;
    (0..n).map(|_| lo + (katalab_next(&mut seed) % span) as i64).collect()
}
#[allow(dead_code)]
fn katalab_text(n: usize, alphabet: &str, mut seed: u64) -> String {
    let a = alphabet.as_bytes();
    (0..n).map(|_| a[(katalab_next(&mut seed) % a.len() as u64) as usize] as char).collect()
}
";

const JSON: &str = r#"trait KatalabJson {
    fn katalab_json(&self) -> String;
}
impl KatalabJson for i64 {
    fn katalab_json(&self) -> String { self.to_string() }
}
impl KatalabJson for bool {
    fn katalab_json(&self) -> String { self.to_string() }
}
impl KatalabJson for String {
    fn katalab_json(&self) -> String {
        let mut out = String::from("\"");
        for c in self.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    }
}
impl<T: KatalabJson> KatalabJson for Vec<T> {
    fn katalab_json(&self) -> String {
        let parts: Vec<String> = self.iter().map(|x| x.katalab_json()).collect();
        format!("[{}]", parts.join(","))
    }
}
"#;

const LIST: &str = "fn katalab_list(a: &[i64]) -> Option<Box<ListNode>> {
    let mut head = None;
    for &v in a.iter().rev() {
        head = Some(Box::new(ListNode { val: v, next: head }));
    }
    head
}
fn katalab_from_list(mut node: Option<Box<ListNode>>) -> Vec<i64> {
    let mut out = Vec::new();
    while let Some(n) = node {
        if out.len() > 100_000 {
            break;
        }
        out.push(n.val);
        node = n.next;
    }
    out
}
";

const TREE: &str = "fn katalab_tree(a: &[Option<i64>]) -> Option<Box<TreeNode>> {
    fn build(a: &[Option<i64>], i: usize, children: &[usize]) -> Option<Box<TreeNode>> {
        let v = (*a.get(i)?)?;
        let left = children.get(2 * i).copied().filter(|&c| c != usize::MAX);
        let right = children.get(2 * i + 1).copied().filter(|&c| c != usize::MAX);
        Some(Box::new(TreeNode {
            val: v,
            left: left.and_then(|c| build(a, c, children)),
            right: right.and_then(|c| build(a, c, children)),
        }))
    }
    // children[2k] and children[2k+1] are the places of the children of place k.
    let mut children = vec![usize::MAX; 2 * a.len()];
    let mut next = 1;
    for (i, v) in a.iter().enumerate() {
        if v.is_none() {
            continue;
        }
        for side in 0..2 {
            if next < a.len() {
                children[2 * i + side] = next;
                next += 1;
            }
        }
    }
    build(a, 0, &children)
}
";

impl Program<'_> {
    pub(super) fn rust(&self) -> String {
        let mut b = String::from("\n// --- KataLab's harness: it calls your function. ---\n");
        if self.generates() {
            b += MAKE;
        }
        b += JSON;
        if self.uses(Type::List) {
            b += LIST;
        }
        if self.uses(Type::Tree) {
            b += TREE;
        }
        b += "fn main() {\n";
        for call in &self.calls {
            b += "    {\n";
            let mut names = Vec::new();
            for (k, (p, a)) in self.pairs(call).enumerate() {
                b += &format!("        let a{k} = {};\n", argument(p.kind, a));
                names.push(format!("a{k}"));
            }
            let mut res = format!("{}({})", self.p.function, names.join(", "));
            if self.p.result.kind == Type::List {
                res = format!("katalab_from_list({res})");
            }
            // The marker is part of the format string: as an argument, clippy warns of a
            // literal for every case, and its warnings count against the limit of the
            // output.
            let marker = string(self.marker).replace('{', "{{").replace('}', "}}");
            let marker = marker.trim_end_matches('"');
            let n = call.case;
            b += &format!(
                "        let t = std::time::Instant::now();
        let r = {res};
        let ms = t.elapsed().as_millis();
        println!({marker}[{n},{{}},{{}}]\", r.katalab_json(), ms);
    }}
"
            );
        }
        b + "}\n"
    }
}

fn string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\0'..' ' | '\x7f' => out.push_str(&format!("\\u{{{:x}}}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn ints(v: &Json) -> String {
    match v.items() {
        [] => "Vec::<i64>::new()".to_owned(),
        _ => format!("vec![{}]", joined(v, |x| x.number().to_owned() + "i64")),
    }
}

fn owned(s: &str) -> String {
    format!("String::from({})", string(s))
}

fn argument(kind: Type, a: &Arg) -> String {
    let v = match a {
        Arg::Value(v) => v,
        Arg::Ints {
            count,
            min,
            max,
            seed,
        } => return format!("katalab_ints({count}, {min}i64, {max}i64, {seed}u64)"),
        Arg::Text {
            length,
            alphabet,
            seed,
        } => return format!("katalab_text({length}, {}, {seed}u64)", string(alphabet)),
    };
    let empty = v.items().is_empty();
    match kind {
        Type::Int => format!("{}i64", v.number()),
        Type::Bool => v.is_true().to_string(),
        Type::Text => owned(v.text()),
        Type::Ints => ints(v),
        Type::Texts if empty => "Vec::<String>::new()".to_owned(),
        Type::Texts => format!("vec![{}]", joined(v, |x| owned(x.text()))),
        Type::Grid if empty => "Vec::<Vec<i64>>::new()".to_owned(),
        Type::Grid => format!("vec![{}]", joined(v, ints)),
        Type::List => format!("katalab_list(&{})", ints(v)),
        Type::Tree => {
            let nodes = joined(v, |x| match x {
                Json::Null => "None".to_owned(),
                x => format!("Some({}i64)", x.number()),
            });
            format!("katalab_tree(&[{nodes}])")
        }
    }
}

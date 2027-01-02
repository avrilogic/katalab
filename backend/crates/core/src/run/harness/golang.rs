//! The harness in Go, a file of its own beside the learner's.

use super::{Arg, Json, Program, Type, joined};

const MAKE: &str = "func katalabNext(state *uint64) uint64 {
	*state += 0x9E3779B97F4A7C15
	z := *state
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

func katalabInts(n int, lo, hi int64, seed uint64) []int {
	out := make([]int, n)
	for i := range out {
		out[i] = int(lo + int64(katalabNext(&seed)%uint64(hi-lo+1)))
	}
	return out
}

func katalabText(n int, alphabet string, seed uint64) string {
	out := make([]byte, n)
	for i := range out {
		out[i] = alphabet[katalabNext(&seed)%uint64(len(alphabet))]
	}
	return string(out)
}

";

const LIST: &str = "func katalabList(a []int) *ListNode {
	var head *ListNode
	for i := len(a) - 1; i >= 0; i-- {
		head = &ListNode{Val: a[i], Next: head}
	}
	return head
}

func katalabFromList(n *ListNode) []int {
	out := []int{}
	for n != nil && len(out) <= 100000 {
		out = append(out, n.Val)
		n = n.Next
	}
	return out
}

";

const TREE: &str = "func katalabInt(v int) *int { return &v }

func katalabTree(a []*int) *TreeNode {
	if len(a) == 0 || a[0] == nil {
		return nil
	}
	root := &TreeNode{Val: *a[0]}
	queue, i := []*TreeNode{root}, 1
	for len(queue) > 0 && i < len(a) {
		n := queue[0]
		queue = queue[1:]
		if i < len(a) && a[i] != nil {
			n.Left = &TreeNode{Val: *a[i]}
			queue = append(queue, n.Left)
		}
		i++
		if i < len(a) && a[i] != nil {
			n.Right = &TreeNode{Val: *a[i]}
			queue = append(queue, n.Right)
		}
		i++
	}
	return root
}

";

impl Program<'_> {
    pub(super) fn golang(&self) -> String {
        let mut b = String::from(
            "// KataLab's harness: it calls your function.\n\npackage main\n\nimport (\n\t\"encoding/json\"\n\t\"fmt\"\n\t\"time\"\n)\n\n",
        );
        if self.generates() {
            b += MAKE;
        }
        if self.uses(Type::List) {
            b += LIST;
        }
        if self.uses(Type::Tree) {
            b += TREE;
        }
        b += "func katalabOut(i int, r any, since time.Time) {\n\tms := time.Since(since).Milliseconds()\n\tb, err := json.Marshal([]any{i, r, ms})\n\tif err != nil {\n\t\tpanic(err)\n\t}\n";
        let marker = string(self.marker);
        b += &format!("\tfmt.Println({marker} + string(b))\n}}\n\nfunc main() {{\n");
        for (i, call) in self.calls.iter().enumerate() {
            let mut names = Vec::new();
            for (k, (p, a)) in self.pairs(call).enumerate() {
                b += &format!("\ta{i}_{k} := {}\n", argument(p.kind, a));
                names.push(format!("a{i}_{k}"));
            }
            let mut res = format!("{}({})", camel(&self.p.function), names.join(", "));
            if self.p.result.kind == Type::List {
                res = format!("katalabFromList({res})");
            }
            let n = call.case;
            b += &format!("\tt{i} := time.Now()\n\tr{i} := {res}\n\tkatalabOut({n}, r{i}, t{i})\n");
        }
        b + "}\n"
    }
}

/// Turns snake_case into camelCase.
fn camel(s: &str) -> String {
    let mut parts = s.split('_');
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let mut letters = part.chars();
        out.extend(letters.next().into_iter().flat_map(char::to_uppercase));
        out.push_str(letters.as_str());
    }
    out
}

/// A text of Go, as strconv.Quote writes it.
pub(super) fn string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\x07' => out.push_str("\\a"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\x0b' => out.push_str("\\v"),
            c if printable(c) => out.push(c),
            '\0'..'\u{80}' => out.push_str(&format!("\\x{:02x}", u32::from(c))),
            '\u{80}'..'\u{10000}' => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push_str(&format!("\\U{:08x}", u32::from(c))),
        }
    }
    out.push('"');
    out
}

/// Whether Go prints it as it is. Rust asks the same of a character, but for a mark that
/// stands alone; so there is a letter before it. And it escapes an apostrophe.
fn printable(c: char) -> bool {
    let after_a_letter: String = ['a', c].iter().collect();
    c == '\'' || after_a_letter.escape_debug().count() == 2
}

fn ints(v: &Json) -> String {
    joined(v, |x| x.number().to_owned())
}

fn argument(kind: Type, a: &Arg) -> String {
    let v = match a {
        Arg::Value(v) => v,
        Arg::Ints {
            count,
            min,
            max,
            seed,
        } => return format!("katalabInts({count}, {min}, {max}, {seed})"),
        Arg::Text {
            length,
            alphabet,
            seed,
        } => return format!("katalabText({length}, {}, {seed})", string(alphabet)),
    };
    match kind {
        Type::Int => v.number().to_owned(),
        Type::Bool => v.is_true().to_string(),
        Type::Text => string(v.text()),
        Type::Ints => format!("[]int{{{}}}", ints(v)),
        Type::Texts => format!("[]string{{{}}}", joined(v, |x| string(x.text()))),
        Type::Grid => {
            let rows = joined(v, |x| format!("{{{}}}", ints(x)));
            format!("[][]int{{{rows}}}")
        }
        Type::List => format!("katalabList([]int{{{}}})", ints(v)),
        Type::Tree => {
            let nodes = joined(v, |x| match x {
                Json::Null => "nil".to_owned(),
                x => format!("katalabInt({})", x.number()),
            });
            format!("katalabTree([]*int{{{nodes}}})")
        }
    }
}

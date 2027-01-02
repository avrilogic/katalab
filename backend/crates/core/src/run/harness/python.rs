//! The harness in Python.

use super::{Arg, Call, Json, Program, Type, golang, quoted};

const MAKE: &str = r#"def _katalab_next(state):
    state = (state + 0x9E3779B97F4A7C15) & 0xFFFFFFFFFFFFFFFF
    z = state
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & 0xFFFFFFFFFFFFFFFF
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & 0xFFFFFFFFFFFFFFFF
    return state, z ^ (z >> 31)
def _katalab_ints(n, lo, hi, seed):
    out, state = [], seed
    for _ in range(n):
        state, z = _katalab_next(state)
        out.append(lo + z % (hi - lo + 1))
    return out
def _katalab_text(n, alphabet, seed):
    out, state = [], seed
    for _ in range(n):
        state, z = _katalab_next(state)
        out.append(alphabet[z % len(alphabet)])
    return "".join(out)
"#;

const LIST: &str = "def _katalab_list(a):
    head = None
    for v in reversed(a):
        head = ListNode(v, head)
    return head
def _katalab_from_list(node):
    out = []
    while node is not None and len(out) <= 100000:
        out.append(node.val)
        node = node.next
    return out
";

const TREE: &str = "def _katalab_tree(a):
    if not a or a[0] is None:
        return None
    root = TreeNode(a[0])
    queue, i = [root], 1
    while queue and i < len(a):
        node = queue.pop(0)
        if i < len(a) and a[i] is not None:
            node.left = TreeNode(a[i]); queue.append(node.left)
        i += 1
        if i < len(a) and a[i] is not None:
            node.right = TreeNode(a[i]); queue.append(node.right)
        i += 1
    return root
";

impl Program<'_> {
    pub(super) fn python(&self) -> String {
        let mut b = String::from(
            "\n\n# --- KataLab's harness: it calls your function. ---\nimport json as _katalab_json\nimport time as _katalab_time\n",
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
        for call in &self.calls {
            let values = quoted(&values(call));
            let args = self.pairs(call).enumerate();
            let args = args.map(|(i, (p, a))| argument(p.kind, i, a));
            let args = args.collect::<Vec<_>>().join(", ");
            let mut res = format!("{}(*_katalab_c)", self.p.function);
            if self.p.result.kind == Type::List {
                res = format!("_katalab_from_list({res})");
            }
            let marker = golang::string(self.marker);
            let n = call.case;
            b += &format!(
                "_katalab_a = _katalab_json.loads({values})
_katalab_c = [{args}]
_katalab_t = _katalab_time.perf_counter()
_katalab_r = {res}
_katalab_ms = int((_katalab_time.perf_counter() - _katalab_t) * 1000)
print({marker} + _katalab_json.dumps([{n}, _katalab_r, _katalab_ms], separators=(',', ':')), flush=True)
"
            );
        }
        b
    }
}

/// The arguments as JSON. Of one that the program makes, this is how; it is not read.
fn values(call: &Call) -> String {
    let one = |a: &Arg| match a {
        Arg::Value(v) => v.write(),
        Arg::Ints {
            count,
            min,
            max,
            seed,
        } => made(*count, 0, *min, *max, "", *seed),
        Arg::Text {
            length,
            alphabet,
            seed,
        } => made(0, *length, 0, 0, alphabet, *seed),
    };
    if call.args.is_empty() {
        return Json::Null.write();
    }
    let all: Vec<String> = call.args.iter().map(one).collect();
    format!("[{}]", all.join(","))
}

fn made(ints: i64, text: i64, min: i64, max: i64, alphabet: &str, seed: u64) -> String {
    let alphabet = quoted(alphabet);
    format!(
        r#"{{"Value":null,"Ints":{ints},"Text":{text},"Min":{min},"Max":{max},"Alphabet":{alphabet},"Seed":{seed}}}"#
    )
}

fn argument(kind: Type, i: usize, a: &Arg) -> String {
    let a = match a {
        Arg::Value(_) => format!("_katalab_a[{i}]"),
        Arg::Ints {
            count,
            min,
            max,
            seed,
        } => format!("_katalab_ints({count}, {min}, {max}, {seed})"),
        Arg::Text {
            length,
            alphabet,
            seed,
        } => format!("_katalab_text({length}, {}, {seed})", quoted(alphabet)),
    };
    match kind {
        Type::List => format!("_katalab_list({a})"),
        Type::Tree => format!("_katalab_tree({a})"),
        _ => a,
    }
}

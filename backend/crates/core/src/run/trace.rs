//! What the stepper shows of a run in assembly (spec 011, story 2).

use std::collections::BTreeMap;

use serde::Deserialize;

/// Each step is the state before one instruction, as changes against the step before.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trace {
    pub steps: Vec<TraceStep>,
    /// "exit", "steps" or "bytes" when the trace was full, or the name of the signal of a
    /// crash, such as "SIGSEGV". Empty if it broke off.
    pub end: String,
}

/// One instruction.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceStep {
    pub line: usize,
    /// Registers that changed, by name.
    pub registers: BTreeMap<String, u64>,
    /// Set when the flags changed.
    pub flags: Option<u64>,
    /// Stack words that changed, by address.
    pub stack: BTreeMap<u64, u64>,
}

/// The names a trace may use, in the order the stepper shows them.
pub const REGISTERS: [&str; 17] = [
    "rax", "rbx", "rcx", "rdx", "rsi", "rdi", "rbp", "rsp", "r8", "r9", "r10", "r11", "r12", "r13",
    "r14", "r15", "rip",
];

/// The limits of a trace.
pub const MAX_TRACE_STEPS: usize = 5000;
const MAX_STACK_WORDS: usize = 16;

#[derive(Deserialize)]
struct End {
    end: String,
    #[serde(default)]
    steps: usize,
}

#[derive(Deserialize)]
struct Row {
    l: usize,
    r: Option<BTreeMap<String, String>>,
    f: Option<String>,
    m: Option<BTreeMap<String, String>>,
}

/// Checks a trace as the runner wrote it (FR-006) and returns it, or nothing if it is not
/// one: it came from the sandbox, where the learner's program could have written it.
/// `lines` is the number of lines of the source; a step on another line is refused.
pub fn parse_trace(text: &str, lines: usize) -> Option<Trace> {
    let mut rows = text.trim_end_matches('\n').split('\n');
    if rows.next() != Some(r#"{"v":1}"#) {
        return None;
    }
    let mut t = Trace::default();
    while let Some(row) = rows.next() {
        if row.starts_with(r#"{"end""#) {
            let last: End = serde_json::from_str(row).ok()?;
            if rows.next().is_some() || last.steps != t.steps.len() || !valid_end(&last.end) {
                return None;
            }
            t.end = last.end;
            break;
        }
        if t.steps.len() == MAX_TRACE_STEPS {
            return None;
        }
        let s = step(serde_json::from_str(row).ok()?, lines)?;
        // The first step has every register.
        if t.steps.is_empty() && (s.registers.len() != REGISTERS.len() || s.flags.is_none()) {
            return None;
        }
        t.steps.push(s);
    }
    (!t.steps.is_empty()).then_some(t)
}

fn step(row: Row, lines: usize) -> Option<TraceStep> {
    let stack = row.m.unwrap_or_default();
    if row.l < 1 || row.l > lines || stack.len() > MAX_STACK_WORDS {
        return None;
    }
    let register = |(name, v): (String, String)| {
        let v = hex(&v)?;
        REGISTERS.contains(&name.as_str()).then_some((name, v))
    };
    let registers = row.r.unwrap_or_default().into_iter().map(register);
    let flags = match row.f {
        Some(f) => Some(hex(&f)?),
        None => None,
    };
    let words = stack.iter().map(|(at, v)| Some((hex(at)?, hex(v)?)));
    Some(TraceStep {
        line: row.l,
        registers: registers.collect::<Option<_>>()?,
        flags,
        stack: words.collect::<Option<_>>()?,
    })
}

fn hex(s: &str) -> Option<u64> {
    if s.len() > 16 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u64::from_str_radix(s, 16).ok()
}

fn valid_end(e: &str) -> bool {
    if ["exit", "steps", "bytes"].contains(&e) {
        return true;
    }
    let signal = e.strip_prefix("SIG").unwrap_or_default();
    !signal.is_empty() && e.len() <= 12 && signal.bytes().all(|b| b.is_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &str = r#"{"l":3,"r":{"rax":"0","rbx":"0","rcx":"0","rdx":"0","rsi":"0","rdi":"0","rbp":"0","rsp":"7ffd0010","r8":"0","r9":"0","r10":"0","r11":"0","r12":"0","r13":"0","r14":"0","r15":"0","rip":"401000"},"f":"202","m":{"7ffd0010":"1"}}"#;

    /// A trace of these rows.
    fn rows(rows: &[&str]) -> String {
        format!("{{\"v\":1}}\n{}\n", rows.join("\n"))
    }

    #[test]
    fn a_trace() {
        let good = rows(&[
            FIRST,
            r#"{"l":4,"r":{"rcx":"5","rip":"401005"}}"#,
            r#"{"l":5,"r":{"rip":"401007"},"f":"246","m":{"7ffd0008":"401020"}}"#,
            r#"{"end":"SIGSEGV","steps":3}"#,
        ]);
        let t = parse_trace(&good, 10).unwrap();
        assert_eq!((t.steps.len(), t.end.as_str()), (3, "SIGSEGV"));
        assert_eq!(t.steps[1].registers["rcx"], 5);
        assert_eq!(t.steps[1].flags, None);
        assert_eq!(t.steps[2].flags, Some(0x246));
        assert_eq!(t.steps[2].stack[&0x7ffd_0008], 0x40_1020);
        // Broken off by a time limit: no end, still a trace.
        assert_eq!(parse_trace(&rows(&[FIRST]), 10).unwrap().end, "");
    }

    #[test]
    fn what_is_none() {
        let words = (1..=17).map(|n| format!(r#""{n:x}":"1""#));
        let words = format!(r#""m":{{{}}}"#, words.collect::<Vec<_>>().join(","));
        let many = FIRST.replace(r#""m":{"7ffd0010":"1"}"#, &words);
        let far = FIRST.replace(r#""l":3"#, r#""l":11"#);
        let end = r#"{"end":"exit","steps":1}"#;
        for (name, bad) in [
            ("no header", format!("{FIRST}\n")),
            ("empty", "{\"v\":1}\n".to_owned()),
            ("line too far", rows(&[&far])),
            (
                "unknown register",
                rows(&[FIRST, r#"{"l":4,"r":{"cr3":"5"}}"#]),
            ),
            ("not hex", rows(&[FIRST, r#"{"l":4,"r":{"rax":"zz"}}"#])),
            ("a sign", rows(&[FIRST, r#"{"l":4,"r":{"rax":"+5"}}"#])),
            (
                "too long",
                rows(&[FIRST, r#"{"l":4,"r":{"rax":"11112222333344445"}}"#]),
            ),
            (
                "first incomplete",
                rows(&[r#"{"l":3,"r":{"rax":"0"},"f":"202"}"#]),
            ),
            ("wrong count", rows(&[FIRST, r#"{"end":"exit","steps":2}"#])),
            ("after the end", rows(&[FIRST, end, FIRST])),
            (
                "a strange end",
                rows(&[FIRST, r#"{"end":"<b>","steps":1}"#]),
            ),
            ("script", "{\"v\":1}\n<script>".to_owned()),
            ("too many words", rows(&[&many])),
        ] {
            assert_eq!(parse_trace(&bad, 10), None, "{name}");
        }
        let mut long = vec![FIRST];
        long.extend([r#"{"l":4,"r":{}}"#; MAX_TRACE_STEPS]);
        assert_eq!(parse_trace(&rows(&long), 10), None);
        long.pop();
        assert!(parse_trace(&rows(&long), 10).is_some());
    }
}

//! Turns what the runner said about a harnessed program into the verdict of a problem.

use std::collections::HashMap;

use serde_json::value::RawValue;

use super::{Json, Outcome, Problem, SOLVED, Type};

/// The verdict of a problem whose function returned something else than expected (spec
/// 009). The runner never says it; the backend does.
pub const WRONG_ANSWER: &str = "wrong_answer";

/// The verdict of a problem whose function took longer on a large case than the limit of
/// its language, or did not finish it in time.
pub const TOO_SLOW: &str = "too_slow";

/// How one case of a problem went.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CaseResult {
    pub index: usize,
    pub example: bool,
    pub passed: bool,
    /// Input, expected and actual may be shown. They are for examples, and for a showable
    /// case that failed; empty otherwise (FR-008).
    pub shown: bool,
    pub input: String,
    pub expected: String,
    pub actual: String,
    /// Of a large case.
    pub size: String,
    /// How long the call took, in milliseconds.
    pub ms: i64,
    /// It took longer than its language may; `correct` says whether the answer was right
    /// nonetheless.
    pub slow: bool,
    pub correct: bool,
}

/// What the harness printed: the result of each case, and what the learner's program
/// printed besides.
#[derive(Debug, Default)]
struct Returned {
    /// As JSON.
    results: HashMap<usize, String>,
    /// How long each call took, measured by the harness.
    ms: HashMap<usize, i64>,
    printed: String,
}

/// Takes the lines behind the marker out of the output.
fn read(output: &str, marker: &str) -> Returned {
    let mut r = Returned::default();
    let mut other = Vec::new();
    for line in output.split('\n') {
        let Some((before, after)) = line.split_once(marker) else {
            other.push(line);
            continue;
        };
        if !before.is_empty() {
            other.push(before);
        }
        let parts: Vec<&RawValue> = serde_json::from_str(after.trim()).unwrap_or_default();
        let (n, result, ms) = match parts[..] {
            [n, result] => (n, result, None),
            [n, result, ms] => (n, result, Some(ms)),
            _ => continue,
        };
        let Ok(n) = n.get().parse::<usize>() else {
            continue;
        };
        r.results.insert(n, result.get().to_owned());
        if let Some(ms) = ms {
            r.ms.insert(n, ms.get().parse().unwrap_or_default());
        }
    }
    r.printed = other.join("\n").trim_end_matches('\n').to_owned();
    r
}

/// Compares a result with the expected one: numbers by value, null as an empty list for
/// lists, and in any order if the problem allows it.
fn same(got: &str, want: &Json, kind: Type, any_order: bool) -> bool {
    let Ok(got) = Json::parse(got) else {
        return false;
    };
    let text = |v: &Json| match v {
        Json::Null if kind.is_list() => "[]".to_owned(),
        v if any_order => v.in_any_order(),
        v => v.canonical(),
    };
    text(&got) == text(want)
}

/// The verdict of a problem from what a runner answered. `submit`: every case ran, and what
/// the program printed is not shown, so that hidden inputs cannot be printed out.
pub fn judged(
    p: &Problem,
    language: &str,
    cases: &[usize],
    mut res: Outcome,
    marker: &str,
    submit: bool,
) -> Outcome {
    let Some(last) = res.steps.last_mut().filter(|s| s.kind == "run") else {
        return res; // it did not compile, or the linter complained
    };
    let mut got = read(&last.output, marker);
    last.output = match submit {
        true => String::new(),
        false => std::mem::take(&mut got.printed),
    };
    let limit = p.limits_ms.get(language).copied().unwrap_or_default();
    res.cases = cases.iter().map(|&n| case(p, n, &got, limit)).collect();
    res.passed = res.cases.iter().filter(|r| r.passed).count();
    res.total = cases.len();
    res.complexity.clone_from(&p.complexity);
    let ran = |r: &&CaseResult| got.results.contains_key(&r.index);
    if res.verdict != SOLVED {
        // It crashed, or a limit ended it; the first case without a result is where. A
        // large case that the time ran out on was too slow.
        if let Some(r) = res.cases.iter().find(|r| !ran(r)) {
            res.failed = place(r.index);
            if res.verdict == "time_limit" && !r.size.is_empty() {
                res.verdict = TOO_SLOW.to_owned();
                res.limit.clear();
            }
        }
    } else {
        // If nothing it returned was wrong, it ended well before all came back.
        let mut failed = res.cases.iter().filter(|r| !r.passed);
        let first = failed.clone().find(ran).or_else(|| failed.next());
        if let Some(r) = first {
            res.failed = place(r.index);
            res.verdict = if r.slow { TOO_SLOW } else { WRONG_ANSWER }.to_owned();
        }
    }
    res
}

fn place(n: usize) -> i32 {
    i32::try_from(n).unwrap_or(i32::MAX)
}

fn case(p: &Problem, n: usize, got: &Returned, limit: i64) -> CaseResult {
    let c = &p.cases[n];
    let actual = got.results.get(&n);
    let correct = actual.is_some_and(|a| same(a, &c.expected, p.result.kind, p.any_order));
    let ms = got.ms.get(&n).copied().unwrap_or_default();
    let slow = actual.is_some() && !c.size.is_empty() && limit > 0 && ms > limit;
    let mut r = CaseResult {
        index: n,
        example: c.example,
        passed: correct && !slow,
        size: c.size.clone(),
        ms,
        slow,
        correct,
        ..CaseResult::default()
    };
    if c.example || (c.showable && !r.passed) {
        r.shown = true;
        let args = p.params.iter().zip(&c.args);
        let args = args.map(|(p, a)| format!("{} = {}", p.name, a.canonical()));
        r.input = args.collect::<Vec<_>>().join("\n");
        r.expected = c.expected.canonical();
        let plain = |a: &String| Json::parse(a).map_or_else(|_| a.clone(), |v| v.canonical());
        r.actual = actual.map(plain).unwrap_or_default();
    }
    r
}

#[cfg(test)]
mod tests {
    use super::super::{Case, Param, Step};
    use super::*;

    #[test]
    fn what_was_printed_and_what_came_back() {
        let r = read(
            "debug 1\nM1[0,[1,2]]\nnoise M1[1,true]\nM1[x]\nM1[2,3,40]\nbye\n",
            "M1",
        );
        assert_eq!(r.results[&0], "[1,2]");
        assert_eq!(r.results[&1], "true");
        assert_eq!((r.results.len(), r.ms.len(), r.ms[&2]), (3, 1, 40));
        assert_eq!(r.printed, "debug 1\nnoise \nbye");
    }

    #[test]
    fn what_is_the_same() {
        for (got, want, kind, any_order, ok) in [
            ("3", "3", Type::Int, false, true),
            ("3.0", "3", Type::Int, false, false),
            ("null", "[]", Type::Ints, false, true),
            ("null", "[]", Type::Ints, true, true),
            ("[2,1]", "[1,2]", Type::Ints, true, true),
            ("[2,1]", "[1,2]", Type::Ints, false, false),
            ("[[2,1],[0]]", "[[0],[2,1]]", Type::Grid, true, true),
            (r#""aé""#, r#""aé""#, Type::Text, false, true),
            ("x", "1", Type::Int, false, false),
        ] {
            let want = Json::parse(want).unwrap();
            assert_eq!(same(got, &want, kind, any_order), ok, "{got} vs {want:?}");
        }
    }

    /// Doubles a number: an example, a hidden case that may be shown, and a large one.
    fn double() -> Problem {
        let case = |n: &str, twice: &str| Case {
            args: vec![Json::parse(n).unwrap()],
            expected: Json::parse(twice).unwrap(),
            ..Case::default()
        };
        Problem {
            function: "double".into(),
            params: vec![Param {
                name: "n".into(),
                kind: Type::Int,
            }],
            cases: vec![
                Case {
                    example: true,
                    ..case("1", "2")
                },
                Case {
                    showable: true,
                    ..case("2", "4")
                },
                Case {
                    size: "n = 9".into(),
                    ..case("9", "18")
                },
            ],
            limits_ms: [("go".to_owned(), 100)].into(),
            complexity: "O(1)".into(),
            ..Problem::default()
        }
    }

    fn ran(verdict: &str, output: &str, submit: bool) -> Outcome {
        let step = Step {
            kind: "run".into(),
            output: output.into(),
            ..Step::default()
        };
        let answer = Outcome {
            verdict: verdict.into(),
            limit: "a limit".into(),
            steps: vec![step],
            ..Outcome::default()
        };
        judged(&double(), "go", &[0, 1, 2], answer, "M", submit)
    }

    #[test]
    fn a_verdict() {
        let good = ran(SOLVED, "hm\nM[0,2,0]\nM[1,4,0]\nM[2,18,100]", false);
        assert_eq!(
            (good.verdict.as_str(), good.passed, good.total),
            (SOLVED, 3, 3)
        );
        assert_eq!((good.steps[0].output.as_str(), good.failed), ("hm", 0));
        let shown: Vec<bool> = good.cases.iter().map(|c| c.shown).collect();
        assert_eq!(shown, [true, false, false]);

        // What a hidden case printed stays hidden, its input does not.
        let wrong = ran(SOLVED, "hm\nM[0,2,0]\nM[1,5,0]\nM[2,18,200]", true);
        assert_eq!((wrong.verdict.as_str(), wrong.failed), (WRONG_ANSWER, 1));
        assert_eq!(wrong.steps[0].output, "");
        let c = &wrong.cases[1];
        assert_eq!(
            (c.input.as_str(), c.expected.as_str(), c.actual.as_str()),
            ("n = 2", "4", "5")
        );

        let slow = ran(SOLVED, "M[0,2,0]\nM[1,4,0]\nM[2,18,101]", true);
        assert_eq!((slow.verdict.as_str(), slow.failed), (TOO_SLOW, 2));
        assert!(slow.cases[2].slow && slow.cases[2].correct && !slow.cases[2].passed);
    }

    #[test]
    fn a_program_that_ended_early() {
        let crashed = ran("program_failed", "M[0,2,0]", true);
        assert_eq!(
            (crashed.verdict.as_str(), crashed.failed),
            ("program_failed", 1)
        );
        let time = ran("time_limit", "M[0,2,0]\nM[1,4,0]", true);
        assert_eq!(
            (time.verdict.as_str(), time.limit.as_str(), time.failed),
            (TOO_SLOW, "", 2)
        );
        let silent = ran(SOLVED, "M[0,2,0]", true);
        assert_eq!((silent.verdict.as_str(), silent.failed), (WRONG_ANSWER, 1));
        let small = ran("time_limit", "M[0,2,0]", true);
        assert_eq!(
            (small.verdict.as_str(), small.limit.as_str()),
            ("time_limit", "a limit")
        );
    }
}

use std::collections::VecDeque;
use std::sync::Mutex;

use super::*;

/// A sandbox that answers as written down. The real one is tested in crates/runner, with
/// real programs.
#[derive(Default)]
struct Script {
    answers: Mutex<VecDeque<Outcome>>,
    commands: Mutex<Vec<Command>>,
    oom: bool,
    hang: bool,
    removed: Mutex<usize>,
}

struct Scripted(Arc<Script>, Option<Place>);

/// The port says that a sandbox removes itself.
impl Drop for Scripted {
    fn drop(&mut self) {
        *self.0.removed.lock().unwrap() += 1;
    }
}

struct Scripts(Arc<Script>);

#[async_trait]
impl Sandboxes for Scripts {
    async fn start(&self, place: Place) -> Result<Box<dyn Sandbox>> {
        Ok(Box::new(Scripted(self.0.clone(), Some(place))))
    }

    async fn count(&self) -> Result<usize> {
        Ok(0)
    }
}

#[async_trait]
impl Sandbox for Scripted {
    async fn run(&self, c: Command) -> Result<Outcome> {
        let within = c.within;
        self.0.commands.lock().unwrap().push(c);
        if self.0.hang {
            tokio::time::sleep(within).await;
            return Ok(Outcome {
                exit_code: -1,
                timeout: true,
                ..Outcome::default()
            });
        }
        let next = self.0.answers.lock().unwrap().pop_front();
        Ok(next.unwrap_or_default())
    }

    async fn out_of_memory(&self, _: bool) -> Result<bool> {
        Ok(self.0.oom)
    }

    async fn remove(mut self: Box<Self>) -> Result<()> {
        self.1 = None;
        Ok(())
    }
}

fn script(answers: impl IntoIterator<Item = Outcome>) -> Script {
    Script {
        answers: Mutex::new(answers.into_iter().collect()),
        ..Script::default()
    }
}

fn ended(exit_code: i32, output: &str) -> Outcome {
    Outcome {
        exit_code,
        output: output.into(),
        ..Outcome::default()
    }
}

fn good() -> Outcome {
    ended(0, "")
}

fn service(script: Script) -> (Service, Arc<Script>) {
    let script = Arc::new(script);
    let limits = Limits {
        build_time: Duration::from_millis(50),
        run_time: Duration::from_secs(1),
        output: 1 << 10,
        memory: 512 << 20,
    };
    let service = Service::new(Arc::new(Scripts(script.clone())), limits, 1);
    (service, script)
}

fn job(language: &str, source: &str) -> Job {
    Job {
        language: language.into(),
        source: source.into(),
        ..Job::default()
    }
}

fn files(named: &[(&str, &str)]) -> BTreeMap<String, String> {
    let owned = named.iter().map(|(n, t)| ((*n).into(), (*t).into()));
    owned.collect()
}

fn has(args: &[String], word: &str) -> bool {
    args.iter().any(|a| a == word)
}

#[tokio::test]
async fn verdicts() {
    let tested = || Job {
        has_tests: true,
        ..job("rust", "x")
    };
    let bad = || ended(1, "why");
    let hang = Script {
        hang: true,
        ..Script::default()
    };
    let out_of_memory = Script {
        oom: true,
        ..script([good(), ended(137, "")])
    };
    let too_much = Outcome {
        overflow: true,
        ..Outcome::default()
    };
    #[rustfmt::skip]
    let cases = [
        ("all good", tested(), script([]), Verdict::Solved, Kind::Run),
        ("build", tested(), script([bad()]), Verdict::DoesNotCompile, Kind::Build),
        ("tests do not build", tested(), script([good(), bad()]), Verdict::DoesNotCompile, Kind::Build),
        ("tests", tested(), script([good(), good(), bad()]), Verdict::TestsFailed, Kind::Test),
        ("lint", tested(), script([good(), good(), good(), bad()]), Verdict::LintFailed, Kind::Lint),
        ("run", tested(), script([good(), good(), good(), good(), bad()]), Verdict::ProgramFailed, Kind::Run),
        ("sandbox gone", job("c", "x"), script([good(), ended(-1, "")]), Verdict::ProgramFailed, Kind::Run),
        ("memory", job("c", "x"), out_of_memory, Verdict::MemoryLimit, Kind::Run),
        ("137 of its own", job("c", "x"), script([good(), ended(137, "")]), Verdict::ProgramFailed, Kind::Run),
        ("output", job("c", "x"), script([good(), too_much]), Verdict::OutputLimit, Kind::Run),
        ("time", job("c", "x"), hang, Verdict::TimeLimit, Kind::Build),
    ];
    for (name, job, script, want, last) in cases {
        let (service, script) = service(script);
        let res = service.check(&job).await.unwrap();
        assert_eq!(res.verdict, want, "{name}");
        assert_eq!(res.steps.last().unwrap().kind, last, "{name}");
        let limit = match want {
            Verdict::MemoryLimit => "512 MB of memory",
            Verdict::OutputLimit => "1 KiB of output",
            Verdict::TimeLimit => "0.05 seconds for compiling and testing",
            _ => "",
        };
        assert_eq!(res.limit, limit, "{name}");
        assert_eq!(*script.removed.lock().unwrap(), 1, "{name}");
        assert_eq!(service.places.available_permits(), 1, "{name}");
    }
}

#[tokio::test]
async fn the_source_goes_in_once() {
    let (service, script) = service(script([]));
    service.check(&job("c", "int main;")).await.unwrap();
    let commands = script.commands.lock().unwrap();
    let source = File {
        name: "exercise.c".into(),
        text: "int main;".into(),
    };
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0].files, [source]);
    assert!(commands[1].files.is_empty());
}

#[test]
fn strict_lints() {
    for strict_lints in [false, true] {
        let j = Job {
            strict_lints,
            ..Job::default()
        };
        let list = steps(Language::Rust, &j);
        assert_eq!(has(&list[1].args, "-Dwarnings"), strict_lints);
    }
}

#[tokio::test]
async fn the_steps_share_what_they_may_write_and_how_long_they_may_build() {
    let tests = Outcome {
        output: vec![0; 1000],
        duration: Duration::from_millis(20),
        ..Outcome::default()
    };
    let (service, script) = service(script([good(), good(), tests]));
    let tested = Job {
        has_tests: true,
        ..job("rust", "x")
    };
    service.check(&tested).await.unwrap();
    let commands = script.commands.lock().unwrap();
    assert_eq!(commands[4].max_output, 24);
    let within: Vec<u128> = commands.iter().map(|c| c.within.as_millis()).collect();
    assert_eq!(within, [50, 50, 50, 30, 1000]);
}

/// Made readable, the output may be longer than the limit.
#[tokio::test]
async fn output_that_is_no_text() {
    let tests = Outcome {
        output: b"a\xff".repeat(400),
        ..Outcome::default()
    };
    let (service, script) = service(script([good(), good(), tests]));
    let tested = Job {
        has_tests: true,
        ..job("rust", "x")
    };
    let res = service.check(&tested).await.unwrap();
    assert_eq!(res.steps[2].output, "a\u{FFFD}".repeat(400));
    assert_eq!(script.commands.lock().unwrap()[4].max_output, 0);
    // As Go's strings.ToValidUTF8: one for each stretch.
    for (raw, want) in [
        (&b"\xff\xfe\xe2\x82a"[..], "\u{FFFD}a"),
        (b"\xffa\xff", "\u{FFFD}a\u{FFFD}"),
        ("ü\u{FFFD}".as_bytes(), "ü\u{FFFD}"),
        (b"", ""),
    ] {
        assert_eq!(readable(raw), want);
    }
}

#[tokio::test]
async fn whoever_leaves_ends_the_job() {
    let (service, script) = service(Script {
        hang: true,
        ..Script::default()
    });
    let taken = service.places.clone().acquire_owned().await.unwrap();
    let soon = Duration::from_millis(10);
    let j = job("c", "x");
    let waiting = tokio::time::timeout(soon, service.check(&j)).await;
    assert!(waiting.is_err() && *script.removed.lock().unwrap() == 0);
    drop(taken);
    let running = tokio::time::timeout(soon, service.check(&j)).await;
    assert!(running.is_err());
    assert_eq!(*script.removed.lock().unwrap(), 1, "the sandbox stayed");
    assert_eq!(service.places.available_permits(), 1);
}

#[tokio::test]
async fn refused() {
    let large = "x".repeat(MAX_SOURCE + 1);
    let with = |named: &[(&str, &str)]| Job {
        files: files(named),
        ..job("c", "x")
    };
    let flag = Job {
        relax: vec!["error".into()],
        ..job("c", "x")
    };
    for (j, why) in [
        (job("c", " \n"), "the source text is empty"),
        (job("c", &large), "the source text is larger than 64 KiB"),
        (job("c", "a\0b"), "the source is not a text in UTF-8"),
        (job("cobol", "x"), "there is no compiler for \"cobol\""),
        (
            with(&[("../x.txt", "")]),
            "the file \"../x.txt\" is not possible",
        ),
        (
            with(&[("exercise.c", "")]),
            "the file \"exercise.c\" is not possible",
        ),
        (
            with(&[("a.txt", &large)]),
            "the file \"a.txt\" is not possible",
        ),
        (flag, "the warning \"error\" always counts"),
    ] {
        let (service, script) = service(script([]));
        let no = service.check(&j).await.unwrap_err();
        assert!(no.is(Why::Invalid) && no.to_string() == why, "{no}");
        assert_eq!(*script.removed.lock().unwrap(), 0, "{why}");
    }
}

#[test]
fn plain_names() {
    for name in ["a.txt", "expected_exit.txt", "input_01.c"] {
        assert!(is_plain(name), "{name}");
    }
    for name in [
        "", ".", "a", "a.", ".txt", "A.txt", "a.b.c", "a.t1", "a.txt\n", "-a.c", "a/b.c",
    ] {
        assert!(!is_plain(name), "{name:?}");
    }
}

/// Assembled in Intel syntax, linked alone or with the harness, run under asmrun (spec 011).
#[tokio::test]
async fn assembly() {
    let alone = steps(Language::Asm, &Job::default());
    assert_eq!(alone.len(), 3);
    assert!(alone[0].args[0] == "as" && has(&alone[0].args, "-msyntax=intel"));
    assert_eq!(alone[1].args[0], "ld");
    assert_eq!(alone[2].kind, Kind::Run);
    assert_eq!(alone[2].args, [steps::ASM_RUN, "./program"]);
    let harness = Job {
        files: files(&[("harness.c", "int main(void) { return 0; }")]),
        ..Job::default()
    };
    let with = &steps(Language::Asm, &harness)[1].args;
    assert!(with[0] == "gcc" && has(with, "harness.c") && has(with, "-no-pie"));

    // The trace is fetched also after a crash, by a command of its own.
    let crash = ended(139, "The program crashed: SIGSEGV");
    let (crashed, script_) = service(script([good(), good(), crash, ended(0, "{\"v\":1}\n")]));
    let source = job("asm", "_start: mov rax, [0]");
    let res = crashed.check(&source).await.unwrap();
    assert_eq!(res.verdict, Verdict::ProgramFailed);
    assert_eq!(res.trace, "{\"v\":1}\n");
    {
        let commands = script_.commands.lock().unwrap();
        assert_eq!(commands[0].files[0].name, "exercise.s");
        assert_eq!(commands[3].args, ["cat", "trace.jsonl"]);
        assert_eq!(commands[3].max_output, MAX_TRACE);
    }
    // A trace that cannot be read is no trace, and no failure.
    let (silent, _) = service(script([good(), good(), good(), ended(1, "")]));
    let res = silent.check(&job("asm", "x")).await.unwrap();
    assert!(res.verdict == Verdict::Solved && res.trace.is_empty());
    // Other languages have none.
    let (other, script_) = service(script([]));
    other.check(&job("c", "x")).await.unwrap();
    assert_eq!(script_.commands.lock().unwrap().len(), 2);
}

/// Story 3 of spec 011: "Show the assembly" compiles to Intel syntax at the level asked for,
/// never runs, and hands the listing back apart.
#[tokio::test]
async fn show_the_assembly() {
    let at = |level: &str, language: &str, source: &str| Job {
        assembly: level.into(),
        ..job(language, source)
    };
    let relaxed = Job {
        relax: vec!["unused-parameter".into()],
        ..at("2", "c", "x")
    };
    let c = assembly_steps(Language::C, &relaxed);
    assert_eq!(c.len(), 1);
    let args = &c[0].args;
    assert_eq!(args[0], "gcc");
    for flag in ["-O2", "-masm=intel", "-Wno-unused-parameter"] {
        assert!(has(args, flag), "{flag}");
    }
    assert!(!args.iter().any(|a| a.starts_with("-fsanitize")));
    let args = &assembly_steps(Language::Rust, &at("0", "rust", "x"))[0].args;
    assert!(args[0] == "rustc" && has(args, "--emit=asm") && has(args, "-Copt-level=0"));

    let (service_, script_) = service(script([good(), ended(0, "main:\n\tret\n")]));
    let source = at("1", "c", "int main(void) { return 0; }");
    let res = service_.check(&source).await.unwrap();
    assert_eq!(res.verdict, Verdict::Solved);
    assert!(res.assembly == "main:\n\tret\n" && res.steps.len() == 1);
    assert_eq!(script_.commands.lock().unwrap()[1].args[0], "awk");

    for (j, why) in [
        (
            at("3", "c", "x"),
            "the level of optimization is 0, 1 or 2, not \"3\"",
        ),
        (
            at("1", "go", "x"),
            "the assembly can be shown for C and Rust only",
        ),
    ] {
        let no = service(script([])).0.check(&j).await.unwrap_err();
        assert!(no.is(Why::Invalid) && no.to_string() == why, "{no}");
    }
}

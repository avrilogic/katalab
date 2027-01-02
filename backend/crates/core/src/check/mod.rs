//! The core of the runner: which commands check a source text, in which order, and what
//! their outcome means. It decides nothing about accounts or waiting; that is the
//! backend's work.

mod steps;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::kernel::{Kind as Why, Result, async_trait, fault, refusal};
use steps::{PRINT_LISTING, assembly_steps, steps};

/// The largest source text in bytes.
pub const MAX_SOURCE: usize = 64 << 10;

/// The budget of a trace, apart from the output. asmrun stops at 2 MiB itself; the rest is
/// room for its last line.
pub const MAX_TRACE: usize = (2 << 20) + (4 << 10);

/// The budget of a listing, apart from the output.
pub const MAX_ASSEMBLY: usize = 512 << 10;

/// The languages the sandbox has a compiler for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Rust,
    C,
    Go,
    Python,
    Cpp,
    /// x86-64 assembly in Intel syntax (spec 011).
    Asm,
}

impl Language {
    pub const ALL: [Language; 6] = [
        Language::Rust,
        Language::C,
        Language::Go,
        Language::Python,
        Language::Cpp,
        Language::Asm,
    ];

    /// As the runner names it.
    pub fn as_str(self) -> &'static str {
        match self {
            Language::Rust => "rust",
            Language::C => "c",
            Language::Go => "go",
            Language::Python => "python",
            Language::Cpp => "cpp",
            Language::Asm => "asm",
        }
    }

    pub fn parse(s: &str) -> Option<Language> {
        Language::ALL.into_iter().find(|l| l.as_str() == s)
    }

    /// The name compilers show in their messages.
    fn file(self) -> &'static str {
        match self {
            Language::Rust => "exercise.rs",
            Language::C => "exercise.c",
            Language::Go => "exercise.go",
            Language::Python => "exercise.py",
            Language::Cpp => "exercise.cpp",
            Language::Asm => "exercise.s",
        }
    }
}

/// One source text and how strictly to check it.
#[derive(Clone, Debug, Default)]
pub struct Job {
    /// As the caller names it; one without a compiler is refused.
    pub language: String,
    pub source: String,
    /// Runs the tests in the source too.
    pub has_tests: bool,
    /// Makes every warning count.
    pub strict_lints: bool,
    /// What the program reads, by plain name.
    pub files: BTreeMap<String, String>,
    /// Names warnings of the C compiler that do not count.
    pub relax: Vec<String>,
    /// If set, the level of optimization ("0", "1" or "2"): then the source is only
    /// compiled, to assembly, and never run (spec 011, story 3). Only for C and Rust.
    pub assembly: String,
}

/// The outcome of a job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Solved,
    DoesNotCompile,
    TestsFailed,
    LintFailed,
    ProgramFailed,
    TimeLimit,
    MemoryLimit,
    OutputLimit,
}

impl Verdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Solved => "solved",
            Verdict::DoesNotCompile => "does_not_compile",
            Verdict::TestsFailed => "tests_failed",
            Verdict::LintFailed => "lint_failed",
            Verdict::ProgramFailed => "program_failed",
            Verdict::TimeLimit => "time_limit",
            Verdict::MemoryLimit => "memory_limit",
            Verdict::OutputLimit => "output_limit",
        }
    }
}

/// Of a step, in the order they run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Build,
    Test,
    Lint,
    Run,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Build => "build",
            Kind::Test => "test",
            Kind::Lint => "lint",
            Kind::Run => "run",
        }
    }
}

/// One command that ran.
#[derive(Clone, Debug)]
pub struct Step {
    pub kind: Kind,
    pub exit_code: i32,
    pub output: String,
    pub truncated: bool,
    pub duration: Duration,
}

/// What came out of a job.
#[derive(Clone, Debug)]
pub struct Checked {
    pub verdict: Verdict,
    /// Says in words which limit was hit; empty otherwise.
    pub limit: String,
    pub steps: Vec<Step>,
    /// The compiler's listing of a job with `assembly` set, without debug sections;
    /// `cut` says it was longer than [`MAX_ASSEMBLY`].
    pub assembly: String,
    pub cut: bool,
    /// What asmrun recorded of a program in assembly for the stepper (spec 011, story 2):
    /// JSON lines, up to [`MAX_TRACE`].
    pub trace: String,
}

/// What the core watches itself. The other limits belong to the sandbox.
#[derive(Clone, Debug)]
pub struct Limits {
    /// For compiling, tests and lints together.
    pub build_time: Duration,
    /// For running the program.
    pub run_time: Duration,
    /// In bytes, of all steps together.
    pub output: usize,
    /// In bytes; only named in the verdict, the sandbox enforces it.
    pub memory: i64,
}

/// A file that goes into a sandbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    pub name: String,
    pub text: String,
}

/// Runs in a sandbox.
#[derive(Clone, Debug)]
pub struct Command {
    pub args: Vec<String>,
    /// Put into the working directory before.
    pub files: Vec<File>,
    /// In bytes. One more, and the command is given up.
    pub max_output: usize,
    /// How long it may take. Then it is given up.
    pub within: Duration,
}

/// How a command ended.
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    /// -1 if the sandbox ended together with the command, or if it was given up.
    pub exit_code: i32,
    /// Until then, if it was given up.
    pub output: Vec<u8>,
    /// There was more output than allowed.
    pub overflow: bool,
    /// It took longer than allowed.
    pub timeout: bool,
    pub duration: Duration,
}

/// One of the jobs at the same time. Whoever holds it takes it.
pub type Place = OwnedSemaphorePermit;

/// The isolated place of one job. Dropped without [`Sandbox::remove`], because the caller
/// has left or something has panicked, it removes itself and keeps its [`Place`] until then.
#[async_trait]
pub trait Sandbox: Send + Sync {
    /// Returns when the command has ended, has written too much, or its time is over.
    async fn run(&self, c: Command) -> Result<Outcome>;

    /// Reports whether the memory limit was hit. `killed` says that the last command died
    /// of SIGKILL, as it does when the kernel takes the memory back; the sandbox may then
    /// wait a moment for its own word.
    async fn out_of_memory(&self, killed: bool) -> Result<bool>;

    /// Ends everything in the sandbox, leaves nothing and gives the place back. Once
    /// begun, it goes on even if nobody waits for it.
    async fn remove(self: Box<Self>) -> Result<()>;
}

/// Makes them.
#[async_trait]
pub trait Sandboxes: Send + Sync {
    async fn start(&self, place: Place) -> Result<Box<dyn Sandbox>>;
    /// How many exist at the moment.
    async fn count(&self) -> Result<usize>;
}

/// Checks jobs.
pub struct Service {
    pub sandboxes: Arc<dyn Sandboxes>,
    pub limits: Limits,
    /// How many jobs at the same time.
    pub capacity: usize,
    /// Those that are free.
    pub places: Arc<Semaphore>,
}

impl Service {
    pub fn new(sandboxes: Arc<dyn Sandboxes>, limits: Limits, capacity: usize) -> Service {
        Service {
            sandboxes,
            limits,
            capacity,
            places: Arc::new(Semaphore::new(capacity)),
        }
    }

    /// Runs a job in a fresh sandbox. It returns an error only if it could not find out the
    /// verdict. Whoever drops it ends the job.
    pub async fn check(&self, j: &Job) -> Result<Checked> {
        let language = j.validate()?;
        let place = self.places.clone().acquire_owned().await;
        let place =
            place.map_err(|_| refusal(Why::Exhausted, "every place of this runner is taken"))?;
        let sandbox = self.sandboxes.start(place).await?;
        let res = self.run(sandbox.as_ref(), language, j).await;
        if let Err(stays) = sandbox.remove().await {
            // A sandbox that stays is worse than a lost verdict.
            let mut why = format!("remove sandbox: {stays}");
            if let Err(e) = res {
                why = format!("{e}\n{why}");
            }
            return Err(fault(why));
        }
        res
    }

    /// Waits until every place is free, and so every sandbox of a job is gone.
    pub async fn idle(&self) {
        let all = self.capacity.try_into().unwrap_or(u32::MAX);
        // Nobody closes it.
        let _ = self.places.acquire_many(all).await;
    }

    async fn run(&self, sandbox: &dyn Sandbox, language: Language, j: &Job) -> Result<Checked> {
        let mut res = Checked {
            verdict: Verdict::Solved,
            limit: String::new(),
            steps: Vec::new(),
            assembly: String::new(),
            cut: false,
            trace: String::new(),
        };
        // The first command also puts the files into the sandbox.
        let mut files = j.packed(language);
        let mut left = self.limits.output;
        let mut build_left = self.limits.build_time;
        let list = if j.assembly.is_empty() {
            steps(language, j)
        } else {
            assembly_steps(language, j)
        };
        for step in list {
            let (within, limit, what) = match step.kind {
                Kind::Run => (self.limits.run_time, self.limits.run_time, "running"),
                _ => (build_left, self.limits.build_time, "compiling and testing"),
            };
            let command = Command {
                args: step.args,
                files: std::mem::take(&mut files),
                max_output: left,
                within,
            };
            let out = sandbox.run(command).await?;
            if step.kind != Kind::Run {
                build_left = build_left.saturating_sub(out.duration);
            }
            if step.kind == Kind::Run && language == Language::Asm {
                res.trace = trace(sandbox).await;
            }
            let failed = out.timeout || out.overflow || out.exit_code != 0;
            let output = match step.kind {
                // The lints repeat the warnings.
                Kind::Build if !failed => String::new(),
                _ => readable(&out.output),
            };
            // What is no text grows when it is made readable, so there may be less than
            // nothing left.
            left = left.saturating_sub(output.len());
            res.steps.push(Step {
                kind: step.kind,
                exit_code: out.exit_code,
                output,
                truncated: out.overflow,
                duration: out.duration,
            });
            if !failed {
                continue;
            }
            // 128: under gVisor the sandbox itself may end with the program.
            let killed = matches!(out.exit_code, 137 | 128 | -1);
            (res.verdict, res.limit) = if sandbox.out_of_memory(killed).await? {
                let limit = format!("{} MB of memory", self.limits.memory >> 20);
                (Verdict::MemoryLimit, limit)
            } else if out.overflow {
                let limit = format!("{} KiB of output", self.limits.output >> 10);
                (Verdict::OutputLimit, limit)
            } else if out.timeout {
                let limit = format!("{} seconds for {what}", limit.as_secs_f64());
                (Verdict::TimeLimit, limit)
            } else {
                (step.failure, String::new())
            };
            return Ok(res);
        }
        if !j.assembly.is_empty() {
            let command = Command {
                args: PRINT_LISTING.map(str::to_owned).to_vec(),
                files: Vec::new(),
                max_output: MAX_ASSEMBLY,
                within: build_left,
            };
            let out = sandbox.run(command).await?;
            res.assembly = readable(&out.output);
            res.cut = out.overflow;
        }
        Ok(res)
    }
}

/// Fetches what asmrun recorded, whatever the program did. A sandbox that is gone or a file
/// that is missing mean no trace, not a failed run.
async fn trace(sandbox: &dyn Sandbox) -> String {
    let command = Command {
        args: ["cat", "trace.jsonl"].map(str::to_owned).to_vec(),
        files: Vec::new(),
        max_output: MAX_TRACE,
        within: Duration::from_secs(5),
    };
    match sandbox.run(command).await {
        Ok(out) if out.exit_code == 0 && !out.overflow && !out.timeout => {
            String::from_utf8(out.output).unwrap_or_default()
        }
        _ => String::new(),
    }
}

/// The output as text: one replacement character for each stretch that is none.
fn readable(output: &[u8]) -> String {
    let mut text = String::with_capacity(output.len());
    let mut broken = false;
    for chunk in output.utf8_chunks() {
        broken &= chunk.valid().is_empty();
        text.push_str(chunk.valid());
        if !chunk.invalid().is_empty() && !broken {
            broken = true;
            text.push('\u{FFFD}');
        }
    }
    text
}

/// The warnings an exercise of Clings may switch off.
const RELAXABLE: [&str; 3] = ["unused-parameter", "unused-variable", "sign-conversion"];

/// Such as `numbers_1.txt`.
fn is_plain(name: &str) -> bool {
    let word = |s: &str, also: fn(u8) -> bool| {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || also(b))
    };
    name.split_once('.').is_some_and(|(stem, ending)| {
        word(stem, |b| b.is_ascii_digit() || b == b'_') && word(ending, |_| false)
    })
}

impl Job {
    fn validate(&self) -> Result<Language> {
        let no = |text: String| Err(refusal(Why::Invalid, text));
        let language = Language::parse(&self.language);
        if !self.assembly.is_empty() {
            if !matches!(self.assembly.as_str(), "0" | "1" | "2") {
                return no(format!(
                    "the level of optimization is 0, 1 or 2, not {:?}",
                    self.assembly
                ));
            }
            if !matches!(language, Some(Language::C | Language::Rust)) {
                return no("the assembly can be shown for C and Rust only".into());
            }
        }
        let Some(language) = language else {
            return no(format!("there is no compiler for {:?}", self.language));
        };
        if self.source.trim().is_empty() {
            return no("the source text is empty".into());
        }
        if self.source.len() > MAX_SOURCE {
            return no(format!(
                "the source text is larger than {} KiB",
                MAX_SOURCE >> 10
            ));
        }
        if self.source.contains('\0') {
            return no("the source is not a text in UTF-8".into());
        }
        let mut size = 0;
        for (name, text) in &self.files {
            size += text.len();
            if size > MAX_SOURCE || !is_plain(name) || name.starts_with("exercise.") {
                return no(format!("the file {name:?} is not possible"));
            }
        }
        for warning in &self.relax {
            if !RELAXABLE.contains(&warning.as_str()) {
                return no(format!("the warning {warning:?} always counts"));
            }
        }
        Ok(language)
    }

    /// The source and the files as they go into the sandbox.
    fn packed(&self, language: Language) -> Vec<File> {
        let file = |name: &str, text: &str| File {
            name: name.to_owned(),
            text: text.to_owned(),
        };
        let others = self.files.iter().map(|(name, text)| file(name, text));
        std::iter::once(file(language.file(), &self.source))
            .chain(others)
            .collect()
    }
}

//! The fixed commands of a language. Of the caller there are only the names of files and
//! warnings in them, which [`Job`] has checked.

use super::{Job, Kind, Language, Verdict};

/// A command and what its failure means.
pub(super) struct Planned {
    pub kind: Kind,
    pub args: Vec<String>,
    pub failure: Verdict,
}

/// Assembly: GNU as in Intel syntax without % before
/// registers, and either a program of its own (`_start`, no C library) or a function that
/// harness.c calls. No PIE, so that absolute addresses work as in the books.
const ASM_FLAGS: &str = "--64 -msyntax=intel -mnaked-reg -g --noexecstack";
const HARNESS_FLAGS: &str =
    "-std=c2x -O0 -g -Wall -Wextra -Werror -no-pie -fdiagnostics-color=always";

/// Runs a program in assembly under ptrace and names the line of a crash
/// (docker/sandbox-host/asmrun.c).
pub(super) const ASM_RUN: &str = "/opt/katalab/asmrun";

/// Flags of g++, like those of gcc: the current standard, warnings as errors, the
/// sanitizers.
const CPP_FLAGS: &str = "-std=c++23 -Wall -Wextra -Werror -Wpedantic -Wshadow -Wformat=2 \
    -Wundef -Wconversion -g -fsanitize=address,undefined -fdiagnostics-color=always";

/// The environment of the go command: the read-only build cache of the image, made with the
/// same flags, no network and no other toolchain.
const GO_ENV: &str = "env HOME=/tmp GOCACHE=/opt/gocache GOTOOLCHAIN=local GOPROXY=off \
    GOFLAGS=-trimpath CGO_ENABLED=0";

/// What rustc and clippy have in common; the lints are Rustlings' own (dev/Cargo.toml of
/// version 6.5).
const RUST_COMMON: &str = "--edition=2024 --color=always \
    --extern=tokio=/opt/crates/libtokio.rlib -L/opt/crates \
    -Funsafe_code -Funstable_features -Adead_code";
const CLIPPY_LINTS: &str =
    "-Fclippy::todo -Fclippy::empty_loop -Dclippy::infinite_loop -Dclippy::mem_forget";

/// Flags of the Makefile of a-hariti/clings for gcc.
const C_FLAGS: &str = "-Wall -Wextra -Werror -Wpedantic -Wshadow -Wformat=2 -Wundef -std=c2x -g \
    -fsanitize=address,undefined -I /opt/clings/include \
    -Wconversion -Wlogical-op -Wduplicated-cond -Wduplicated-branches -fdiagnostics-color=always";

/// The file the compiler writes assembly into.
const LISTING: &str = "listing.s";

/// Drops the debug sections of a listing; what stays is code, data and the .loc lines that
/// tie instructions to lines of the source.
const NO_DEBUG: &str = r#"/^[ \t]*\.section[ \t]/ { keep = ($2 !~ /^\.debug/) } /^[ \t]*\.(text|data|bss)/ { keep = 1 } keep"#;

/// Prints the listing.
pub(super) const PRINT_LISTING: [&str; 3] = ["awk", NO_DEBUG, LISTING];

/// One argument for each word.
fn words(parts: &[&str]) -> Vec<String> {
    let all = parts.iter().flat_map(|p| p.split_ascii_whitespace());
    all.map(str::to_owned).collect()
}

fn relaxed(j: &Job) -> impl Iterator<Item = String> {
    j.relax.iter().map(|w| format!("-Wno-{w}"))
}

pub(super) fn steps(language: Language, j: &Job) -> Vec<Planned> {
    let build = |args| Planned {
        kind: Kind::Build,
        args,
        failure: Verdict::DoesNotCompile,
    };
    let lint = |args| Planned {
        kind: Kind::Lint,
        args,
        failure: Verdict::LintFailed,
    };
    let run = |args: &[&str]| Planned {
        kind: Kind::Run,
        args: words(args),
        failure: Verdict::ProgramFailed,
    };
    let src = language.file();
    match language {
        Language::Go => {
            // Files of Go are built along: the harness of a problem is one.
            let others = j.files.keys().filter(|name| name.ends_with(".go"));
            let srcs = || {
                let others = others.clone().cloned();
                std::iter::once(src.to_owned()).chain(others)
            };
            let mut compile = words(&[GO_ENV, "go build -o program"]);
            compile.extend(srcs());
            let mut vet = words(&[GO_ENV, "go vet"]);
            vet.extend(srcs());
            vec![build(compile), lint(vet), run(&["./program"])]
        }
        Language::Cpp => vec![
            build(words(&["g++", CPP_FLAGS, src, "-o program"])),
            run(&["./program"]),
        ],
        Language::Asm => {
            let link = if j.files.contains_key("harness.c") {
                words(&["gcc", HARNESS_FLAGS, "harness.c exercise.o -o program"])
            } else {
                words(&["ld exercise.o -o program"])
            };
            vec![
                build(words(&["as", ASM_FLAGS, src, "-o exercise.o"])),
                build(link),
                run(&[ASM_RUN, "./program"]),
            ]
        }
        Language::Python => {
            // Isolated: no environment, no user site, no bytecode files.
            let mut compile = words(&["python3 -I -B -c"]);
            compile
                .push("import sys; compile(open(sys.argv[1]).read(), sys.argv[1], 'exec')".into());
            compile.push(src.into());
            vec![build(compile), run(&["python3 -I -B", src])]
        }
        Language::C => {
            let mut gcc = words(&["gcc", C_FLAGS]);
            gcc.extend(relaxed(j));
            gcc.extend(words(&[src, "-o program"]));
            vec![build(gcc), run(&["./program"])]
        }
        Language::Rust => {
            let rustc = |rest: &str| build(words(&["rustc", RUST_COMMON, rest]));
            let mut list = vec![rustc("-Cpanic=abort exercise.rs -o program")];
            if j.has_tests {
                list.push(rustc("--test exercise.rs -o tests"));
                list.push(Planned {
                    kind: Kind::Test,
                    args: words(&["./tests --color=always --format=pretty"]),
                    failure: Verdict::TestsFailed,
                });
            }
            let driver = "clippy-driver --test --emit=metadata";
            let strict = if j.strict_lints { "-Dwarnings" } else { "" };
            let rest = "exercise.rs -o lint.rmeta";
            list.push(lint(words(&[
                driver,
                RUST_COMMON,
                CLIPPY_LINTS,
                strict,
                rest,
            ])));
            list.push(run(&["./program"]));
            list
        }
    }
}

/// Compiles without running: the build command of the language, told to write assembly in
/// Intel syntax at the level asked for. C leaves out the sanitizers, whose calls would drown
/// the learner's code, and -Werror: some warnings come only with optimization, and a listing
/// is no verdict on the code.
pub(super) fn assembly_steps(language: Language, j: &Job) -> Vec<Planned> {
    let (src, level) = (language.file(), &j.assembly);
    let args = if language == Language::C {
        let mut gcc = words(&["gcc", C_FLAGS]);
        gcc.retain(|f| !f.starts_with("-fsanitize") && f != "-Werror");
        gcc.extend(relaxed(j));
        let optimize = format!("-g1 -O{level} -S -masm=intel -fno-asynchronous-unwind-tables");
        gcc.extend(words(&[&optimize, src, "-o", LISTING]));
        gcc
    } else {
        let optimize = format!("-Cpanic=abort --emit=asm -Copt-level={level} -Cdebuginfo=1");
        let intel = "-Cllvm-args=-x86-asm-syntax=intel";
        words(&["rustc", RUST_COMMON, &optimize, intel, src, "-o", LISTING])
    };
    vec![Planned {
        kind: Kind::Build,
        args,
        failure: Verdict::DoesNotCompile,
    }]
}

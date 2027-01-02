//! What the runner says: whom it lets in, which line a mistake is in, and what assembly
//! brings besides. `common` says which runner.

mod common;

use std::time::{Duration, Instant};

use common::{Wrong, client, program, runner, short};
use connectrpc::ErrorCode;
use katalab_api::runner::CheckRequest;

#[tokio::test]
async fn not_the_backend() {
    let Some(_runner) = runner().await else {
        return;
    };
    let mut wrong = Wrong::default();
    for token in ["", "wrong"] {
        let job = program("c", "int main(void){return 0;}");
        let answer = client(token).check(job).await;
        let code = answer.as_ref().err().map(|e| e.code);
        if code != Some(ErrorCode::Unauthenticated) {
            wrong.add(format!("token {token:?}: {answer:?}"));
        }
    }
    wrong.nothing();
}

#[tokio::test]
async fn messages_name_the_line() {
    let Some(r) = runner().await else { return };
    let mut wrong = Wrong::default();
    for (language, source, line) in [
        (
            "rust",
            "fn main() {\n    let x: i32 = \"a\";\n}\n",
            "exercise.rs:2:",
        ),
        ("c", "int main(void) {\n    return a;\n}\n", "exercise.c:2:"),
    ] {
        let (res, out) = r.run(program(language, source)).await;
        if res.verdict != "does_not_compile" || !out.contains(line) {
            wrong.add(format!("{language}: {}\n{out}", res.verdict));
        }
    }
    wrong.nothing();
}

/// Story 1, scenarios 2 and 4: an assembler error names its line, and a crash names the
/// signal, the address and the line.
#[tokio::test]
async fn assembly_errors() {
    let Some(r) = runner().await else { return };
    let mut wrong = Wrong::default();
    let three = ".globl _start\n_start:\n    mov rax, rbx, rcx\n";
    let (res, out) = r.run(program("asm", three)).await;
    if res.verdict != "does_not_compile" || !out.contains("exercise.s:3") {
        wrong.add(format!("{}\n{out}", res.verdict));
    }
    let null = ".globl _start\n_start:\n    xor eax, eax\n    mov rax, [rax]\n";
    let (res, out) = r.run(program("asm", null)).await;
    let says = ["SIGSEGV", "line 4", "mov rax, [rax]", "address 0x0"];
    if res.verdict != "program_failed" || !says.iter().all(|s| out.contains(s)) {
        wrong.add(format!("{}\n{out}", res.verdict));
    }
    wrong.nothing();
}

/// Spec 011, story 3: a program that would print is not run if only its assembly is asked
/// for. `exercises.rs` has the assembly of every exercise.
#[tokio::test]
async fn shown_assembly_is_not_run() {
    let Some(r) = runner().await else { return };
    let source = "#include <stdio.h>\nint main(void) { puts(\"RAN\"); return 0; }\n";
    let asked = CheckRequest {
        assembly: "1".into(),
        ..program("c", source)
    };
    let (res, _) = r.run(asked).await;
    let ran = res.steps[0].output.contains("RAN");
    assert!(!ran && res.assembly.contains("puts"), "{res:?}");
}

/// Spec 011, story 2 and SC-002: a run in assembly brings the trace of its steps: to the
/// end, to a crash, or cut at 5,000 steps without changing the verdict, all within 3
/// seconds.
#[tokio::test]
async fn assembly_trace() {
    let Some(r) = runner().await else { return };
    let mut wrong = Wrong::default();
    let count = |n: u32| {
        format!(
            ".globl _start\n_start:\n    mov ecx, {n}\n1:\n    dec ecx\n    jnz 1b\n    mov eax, 60\n    xor edi, edi\n    syscall\n"
        )
    };
    let crash = ".globl _start\n_start:\n    xor eax, eax\n    mov rax, [rax]\n".to_owned();
    for (name, source, verdict, end, steps) in [
        (
            "short",
            count(3),
            "solved",
            r#"{"end":"exit","steps":10}"#,
            10,
        ),
        (
            "crash",
            crash,
            "program_failed",
            r#"{"end":"SIGSEGV","steps":2}"#,
            2,
        ),
        (
            "long",
            count(100_000),
            "solved",
            r#"{"end":"steps","steps":5000}"#,
            5000,
        ),
    ] {
        let start = Instant::now();
        let (res, _) = r.run(program("asm", source)).await;
        let took = start.elapsed();
        let lines: Vec<&str> = res.trace.trim().split('\n').collect();
        let (first, last) = (lines[0], lines[lines.len() - 1]);
        if res.verdict != verdict
            || first != r#"{"v":1}"#
            || last != end
            || lines.len() != steps + 2
        {
            let (is, lines) = (&res.verdict, lines.len());
            wrong.add(format!("{name}: {is}, {lines} lines, last {last:?}"));
        }
        println!("{name}: {} bytes of trace in {took:.3?}", res.trace.len());
        if took > Duration::from_secs(3) {
            wrong.add(format!("{name} took {took:.3?} (SC-002: 3 s)"));
        }
    }
    // Through a harness: only the lines of exercise.s.
    let sum = &katalab_content::asm::load().1["sum-array"];
    let asked = CheckRequest {
        files: sum.files().into_iter().collect(),
        ..program("asm", &sum.solution)
    };
    let (res, _) = r.run(asked).await;
    if res.verdict != "solved" || !res.trace.contains(r#""l":"#) || res.trace.contains(r#""l":0"#) {
        wrong.add(format!("{}\n{}", res.verdict, short(&res.trace, 500)));
    }
    wrong.nothing();
}

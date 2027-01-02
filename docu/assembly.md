# The assembly course

What [spec 011](../specs/011-assembly/spec.md) has built so far: a course of
exercises in x86-64 assembly for Linux in Intel syntax with a stepper, and
"Show the assembly" beside every exercise in C and Rust
([plan](../specs/011-assembly/plan.md)).

## Content

Everything is written for KataLab, in `backend/asm`, by hand (not by
`scripts/exercises.py`):

| File | Holds |
|---|---|
| `course.json` | id `assembly`, name, description, lessons in order with their exercises |
| `lessons/<lesson>.md` | the introduction of a lesson, shown on the course page |
| `exercises/<id>/exercise.json` | title, one sentence, concepts (main one first, in the area *Low level and assembly*), and for a program its expected `exit` and `output` |
| `exercises/<id>/task.md`, `hint.md` | the task with the registers and the calling convention it needs; the hint |
| `exercises/<id>/starter.s`, `solution.s` | what the learner starts with (it fails) and the model solution (it passes) |
| `exercises/<id>/harness.c` | for a function: the C program that calls it with test values, prints each case and stops at the first wrong one |

An exercise id never changes; saved work hangs on `assembly/<id>`. The tests
of `backend/crates/content` (complete, known concepts) and those in
`backend/crates/runner/tests/exercises.rs` (with a runner: every solution passes,
every starter fails) guard new exercises.

The course is listed once a runner names `asm` among its languages, so an
old runner never gets assembly to check. It is in no language of the
profile's choice on For You, like algorithms, and not brought back for
reviews yet.

## Running

`docu/runner.md` has the commands. In short: assemble, link alone or with
the harness, run under `asmrun`, which names a crash with signal, address,
line and its text, and compares the expected exit code and output.

## The stepper

Every run in assembly brings the steps of its program (story 2). `asmrun`
puts a breakpoint on each instruction of `exercise.s`, and from the first
one it reaches it single-steps while the program stays in `exercise.s`;
code elsewhere (the C library, the harness) runs at full speed between
breakpoints. For each step it writes one JSON line into `trace.jsonl`: the
line, the registers and flags that changed, and the changed words of the 16
above `rsp`. After 5,000 steps or 2 MiB it stops tracing and lets the
program run on; a crash ends the trace with its signal. The runner fetches
the file with a command of its own, whatever the verdict.

The backend checks the form (`run::parse_trace`: header, lines within the
source, known registers, hex values, counts, the end) and hands it on in
`RunResult.trace`; a trace that is not one is dropped. Nothing of it is
stored. The page rebuilds every state once (`webui/src/lib/asm/stepper.ts`),
so going back and forth is an index: buttons, a slider, the keys ← → Home
End, values as hex, signed, unsigned or characters, and the current line
marked in the editor.

One step costs about 0.26 ms under gVisor, which is why the cap is 5,000
and not 10,000 (plan, *Complexity Tracking*).

## Show the assembly

For members, on exercises in C and Rust: `RunService.ShowAssembly` compiles
the code in the editor at the level None, Some or Full (`-O0`, `-O1`,
`-O2`), waits in the line like a run and is noted nowhere. The page parses
the listing (`webui/src/lib/asm/listing.ts`): `.file` and `.loc` tie each
instruction to a line of the source, directives and labels nobody jumps to
are hidden, only functions with a line of the learner's file are shown, and
Rust names are read back from their mangled form. Hovering a line of either
side marks its partners on the other.

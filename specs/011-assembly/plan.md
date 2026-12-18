# Implementation Plan: Assembly

**Branch**: `011-assembly` | **Date**: 2026-12-18 | **Spec**: [spec.md](spec.md)

Order of building as in the spec: step 1 is story 1 with the first 15
exercises and story 3 ("Show the assembly"); step 2 is story 2 (the stepper)
and the rest of the first wave; step 3 the explainers of story 4.

## Proven first: single-stepping under gVisor

The assumption of the spec holds. On 2026-12-18, in the sandbox image under
gVisor as user `nobody`, without capabilities and with `no-new-privileges`, a
small tracer in C (`fork`, `PTRACE_TRACEME`, `execv`, then
`PTRACE_SINGLESTEP` and `PTRACE_GETREGS`) stepped a loop of `_start` through
all its 20 instructions with registers and flags, and caught a `SIGSEGV`
with the address of the instruction. So no emulator is needed: the tracer
runs the learner's program itself.

```mermaid
flowchart LR
    S[exercise.s] -- "as -msyntax=intel -mnaked-reg -g" --> O[exercise.o]
    O -- "ld, or gcc with the harness.c" --> P[program]
    P --> A["/opt/katalab/asmrun ./program"]
    A -- ptrace: continue, or single steps --> P
    A -- crash: signal, address, line --> V[verdict text]
    A -- "step 2: trace file" --> T[trace, own budget]
```

## The runner (stories 1 and 3)

**A new language `asm`** in `check`, with fixed commands (FR-004):

1. *build*: `as --64 -msyntax=intel -mnaked-reg -g --noexecstack exercise.s -o exercise.o`.
   Its errors name `exercise.s:<line>` like those of the other compilers.
2. *build*: with a `harness.c` among the files,
   `gcc -std=c2x -O0 -g -Wall -Wextra -Werror -no-pie harness.c exercise.o -o program`;
   without one, `ld exercise.o -o program` (a program of its own with
   `_start`, no C library). `-no-pie`, so that `mov rax, [table]` and other
   absolute addresses work as in the books.
3. *run*: `/opt/katalab/asmrun ./program`. `asmrun` is a small program in C
   built into the image (`docker/sandbox-host/asmrun.c`). It starts the
   program under `ptrace`, passes its output through and ends with its exit
   code. If the program dies of a signal, it prints the signal, the address of
   the instruction, its line and the text of that line
   (`addr2line` of binutils, already in the image), and exits with 128 plus the
   signal (FR, story 1 scenario 4). Where the files hold `expected_exit.txt` or
   `expected_output.txt`, it compares those and says what differs. In step 2 it
   also writes the trace.

The assembler and linker of the existing suite are enough; the image grows
only by `asmrun` (a few kilobytes). Hostile programs in assembly join
`backend/internal/check/rpc` (FR-004, SC-004): endless loop, memory by `brk`
and `mmap`, `fork` in a loop, network by raw `socket`/`connect` system calls,
`execve` of a shell, writing into the code, `ptrace` of the tracer by the
program, reading files of the host, output without end.

**"Show the assembly"** is a job with the field `assembly` set to the level
(`0`, `1`, `2`: none, some, full). The runner then compiles only, never runs
(FR-007):

- C: the build command of the exercise with `-S -masm=intel -O<level>
  -fno-asynchronous-unwind-tables`, without the sanitizers (their calls would
  drown the learner's code) and without `-Werror` (some warnings come only
  with optimization, and a listing is no verdict). These are the deviations
  from "the same flags", noted here.
- Rust: the build command with `--emit=asm -C opt-level=<level> -C
  llvm-args=-x86-asm-syntax=intel -C debuginfo=1`.

Debug sections are cut in the sandbox (an `awk` over sections), so what
comes back is code and `.loc` lines. It travels in its own field with its own
budget of 512 KiB, apart from the 64 KiB of output, and Connect compresses
it. The page parses it (`webui/src/lib/asm/listing.ts`, pure, with tests):
`.file`/`.loc` give each instruction its source line, directives and labels
nobody jumps to are hidden, and only functions with a line in the learner's
file are shown. Intel syntax only, as the course; AT&T stays on the *Later*
list of this plan.

**Contract**: `RunService.ShowAssembly(exercise_id, source, level)` returns
the listing or the build output with its verdict. It goes through the same
line and limits as a run and is recorded nowhere: not on the concept map, not
as a solution. Members only, as every new call; opening it to guests is a
decision for Jean. The runner gets `CheckRequest.assembly` and
`CheckResponse.assembly`; a runner without `asm` in its languages is not asked
for either.

## The course (story 1)

**Content** in `backend/asm`, written for KataLab like `problems` and
`design` (not by `scripts/exercises.py`):

```
backend/asm/course.json            lessons in order, each with its exercises
backend/asm/<lesson>.md            introduction of a lesson
backend/asm/<id>/exercise.json     title, description, concepts, kind, expected exit or output
backend/asm/<id>/task.md           the task, registers and calling convention it needs
backend/asm/<id>/hint.md
backend/asm/<id>/starter.s         what the learner starts with; it fails
backend/asm/<id>/solution.s        the model solution; it passes
backend/asm/<id>/harness.c         for exercises that ask for a function
```

Two kinds: a **program** (`_start`, checked by exit code and output) and a
**function** (a C harness calls it with test values, prints each case and
fails at the first wrong one, story 1 scenario 3). The course is a course of
the kind `exercises` with the language `asm`, so the exercise page, saving,
live sync, guests, belts and the tutor work as they do for Clings. A test of
the package proves every exercise complete with known concepts; a test with
the runner proves for each that the solution passes and the starter fails
(FR-003), like `TestProblems`.

**The first 15** (step 1): exit code 42; add two numbers; subtract and
negate; multiply and divide; a value from memory; write "Hello" with the
system call `write`; compare and jump; a loop that counts; sum of an array;
the length of a string; a function that returns the larger of two; the
calling convention with six arguments; the stack: push, pop and a local; a
function that calls a C function (`puts`); flags and unsigned compare. The
rest of the first wave (to about 40) comes in step 2: bits and shifts,
strings, recursion, the stack frame, structs in memory, system calls `read`
and `exit_group`, a small `memcpy`, a jump table, and calls in both
directions.

**Concepts** (FR-003) in the area *Low level and assembly*, beside `bits` and
`linkage`: `registers`, `asm-arithmetic`, `addressing`, `asm-flow` (compare,
flags, jumps), `asm-stack`, `calling-convention`, `syscalls`. They count on
the map like any exercise; the course is in no language of the profile's
choice, as algorithms is.

**Editor colours** (FR-008): a Monarch grammar for x86-64 in Intel syntax in
`webui/src/lib/learn/monaco.ts` (mnemonics, registers, numbers, labels,
directives, comments with `#` and `;`).

## The stepper (story 2, step 2)

`asmrun` single-steps the first 5,000 instructions inside the learner's
code (it continues through the C library and the harness without recording
them), then lets the program run on (scenario 4: the verdict is not
affected). Per step it keeps the address, the registers that changed, the
flags and the bytes of the stack that changed; at the end it turns addresses
into lines with one call of `addr2line`. The trace is written as compact
JSON lines into a file and comes back by a last command into
`CheckResponse.trace`, capped at 2 MiB. The backend checks its form (FR-006:
counts, register names, lengths) before it hands it on in `RunResult.trace`;
nothing of it is stored. The page rebuilds every state from the deltas once,
so going back and forth is an index into an array (SC-002). Built from
KataLab's parts: a grid of registers, lamps for flags, a column for the stack,
a slider and buttons, keys `←`/`→`/`Home`/`End`, views hex, signed,
unsigned, characters; it fits 360 pixels.

## Explainers (story 4, step 3)

In the style of spec 005, computed in the browser: registers, the stack
frame (a call pushes the return address, the frame and the locals step by
step), the calling convention, two's complement and flags, addressing modes,
a system call. Each links to the exercises that use it (`explainers.ts`,
`explainers.json`).

## Testing

- Rules: commands of `asm` and the assembly job in `check_test.go`; the form
  check of a trace in `run`.
- Runner: the hostile programs in assembly, and every exercise's solution
  passes while its starter fails, with `KATALAB_TEST_REQUIRE_RUNNER=1`.
- Contract: API tests for the scenarios of stories 1 and 3 (and 2 in step
  2); browser tests of the exercise page with assembly, of "Show the
  assembly" on a C exercise, and of the stepper.
- SC-003: "Show the assembly" for every exercise of Clings and Rustlings,
  timed, in the runner test.

## Rolling out

Each step needs a new sandbox image; it is rolled out to VM 103 with
`deploy/runner/update.sh`, checked with the hostile programs against the live
runner, and rolled back if they fail. The backend offers `asm` only once a
runner names it among its languages.

## Complexity Tracking

| Deviation | Why |
|---|---|
| A program of our own in the sandbox image (`asmrun`) | Crash reports with line and the trace need `ptrace`; `gdb` would add about 30 MB and a scripting layer for less control. |
| 5,000 steps instead of the suggested 10,000 (FR-005, SC-002) | Under gVisor one single step costs about 0.26 ms, the stop and the continue of the program, whatever the tracer does in between (measured 2026-12-18: 10,000 steps 2.6 s alone, 4.6 s for a whole run). 5,000 keep a whole run within 3 s; no exercise needs more than a few hundred unless a test value is large or the code loops by mistake. Code between breakpoints (the C library, the harness) runs at full speed and is not counted. |
| A second output budget (assembly, trace) | The 64 KiB of output are for what a learner prints; a listing of Rust or a trace of 10,000 steps is larger and is data, not output. |

## Later

- AT&T syntax in "Show the assembly".
- Reviews of assembly exercises in For You.

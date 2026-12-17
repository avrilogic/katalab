# Feature Specification: Assembly

**Feature Branch**: `011-assembly`

**Created**: 2026-12-17

**Status**: Agreed by Jean (2026-12-17), with all recommended decisions

**Input**: User description: "An assembler course. I would find it just great, because here one understands what happens at the fundamental level, which is often very good for system languages."

## The idea in one picture

```mermaid
flowchart LR
    X[Exercise:<br/>own text, starter in assembly,<br/>tests] --> R[Runner: assemble, link, run,<br/>same sandbox as today]
    R --> V[Verdict and output]
    R -- trace of steps --> S[Stepper in the page:<br/>registers, flags, stack,<br/>memory, current line]
    C[C or Rust exercise] -- "Show the assembly" --> A[Compiler output<br/>beside the source, lines linked]
```

Learners write small programs in assembly, see every instruction change
registers and memory, and connect it to the C and Rust they already know.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Write assembly and run it (Priority: P1)

A course of exercises in x86-64 assembly: from moving a number into a
register to calling C functions, each checked by tests like the other
courses.

**Why this priority**: This is the course Jean asked for.

**Independent Test**: Solve the first ten exercises in the browser, from "return 42 as exit code" to a loop that sums an array.

**Acceptance Scenarios**:

1. **Given** an exercise, **When** it opens, **Then** it shows the task, the starter in assembly, a hint, and the registers and calling convention it needs.
2. **Given** code, **When** the learner runs it, **Then** it is assembled, linked and run in the sandbox, and the verdict says whether the tests passed; assembler errors point to their line.
3. **Given** an exercise that asks for a function, **When** it runs, **Then** a small C harness calls it with test values and compares the result, so the learner writes only the function.
4. **Given** a crash, **When** it happens, **Then** the verdict names the signal and the instruction and address where it happened.

---

### User Story 2 - See every step (Priority: P1)

After a run, the learner steps through their program forward and back and
sees registers, flags, the stack and a piece of memory change with each
instruction.

**Why this priority**: Assembly without seeing the machine is just text. This is what makes "what happens at the fundamental level" visible.

**Independent Test**: Run a loop, step back three instructions, and see the counter register and the zero flag as they were.

**Acceptance Scenarios**:

1. **Given** a finished run, **When** the learner opens the stepper, **Then** the current line is marked in the editor, and registers, flags and stack show their state; values that changed in the last step are highlighted.
2. **Given** the stepper, **When** the learner goes forward, back, to the start or to the end, **Then** everything changes at once, in the browser, without a new run.
3. **Given** a value, **When** the learner switches its view, **Then** it is shown as hex, signed, unsigned or characters.
4. **Given** a program that runs long, **When** it is traced, **Then** the trace stops after a fixed number of steps and says so; the verdict is not affected.

---

### User Story 3 - From C to the machine (Priority: P1)

In any C or Rust exercise, "Show the assembly" shows what the compiler made
of the learner's code, with lines linked both ways.

**Why this priority**: The bridge Jean means: assembly explains the system languages KataLab already teaches, and the explainer on optimizations (spec 005) gets real code.

**Independent Test**: Open a C exercise, show the assembly, hover over a line of C and see its instructions marked, then switch from `-O0` to `-O2` and see the loop change.

**Acceptance Scenarios**:

1. **Given** a C or Rust exercise, **When** the learner presses "Show the assembly", **Then** the compiler runs in the sandbox, and its output appears beside the source, without noise (directives and labels nobody needs are hidden).
2. **Given** a line of source, **When** it is hovered or selected, **Then** its instructions are marked, and the other way round.
3. **Given** the optimization level, **When** it is changed (none, some, full), **Then** the output is made again.
4. **Given** the tutor, **When** the learner asks about an instruction, **Then** the tutor gets the source and the assembly and explains it (spec 006).

---

### User Story 4 - Explainers for the machine (Priority: P2)

Explainers in the style of spec 005 for registers, the stack frame, the
calling convention, two's complement and flags, addressing modes, and how a
system call works.

**Why this priority**: They carry the course, but the exercises have hints from the start.

**Acceptance Scenarios**:

1. **Given** the stack frame, **When** the learner calls a function in the explainer, **Then** return address, saved registers and locals appear on the stack step by step.
2. **Given** each explainer, **When** it is done, **Then** it links to the exercises that use it.

---

### User Story 5 - A second architecture (Priority: P3)

The same first exercises for ARM64 or RISC-V, run in an emulator inside the
sandbox, to show what is the same and what differs.

**Why this priority**: Interesting for those who know x86 already; phones and newer Macs run ARM64. Not needed to start.

### Edge Cases

- A program that never ends or jumps into nowhere: the time limit of the sandbox ends it; the trace shows the last steps.
- System calls other than `write` and `exit`: the sandbox allows what gVisor allows; network and new processes stay forbidden as for every language.
- Self-modifying code, writing into the code segment: crashes with a clear verdict, as on a normal system.
- Intel and AT&T syntax: one is chosen for the course (see Decisions); "Show the assembly" offers both.
- A trace that would be large: capped in steps and bytes, and sent compressed.

## Requirements *(mandatory)*

### Functional Requirements

**Course**

- **FR-001**: The course MUST target x86-64 Linux, in one syntax, with exercises written for KataLab; ids never change.
- **FR-002**: The course MUST start with no knowledge of assembly and lead from registers and arithmetic over memory, loops, the stack and functions to the calling convention, calls into C and system calls. A first wave has about 40 exercises.
- **FR-003**: Every exercise MUST name its concepts (spec 008) and be checked in CI with its model solution.

**Running**

- **FR-004**: Assembly MUST be assembled and linked in the existing sandbox with gVisor, no network and the same limits; the hostile programs of `backend/internal/check/rpc` MUST exist in assembly too.
- **FR-005**: A trace MUST be recorded in the sandbox by single-stepping the program, capped at a number of steps (suggestion: 10,000) and bytes; it contains registers, flags, the changed bytes of the stack and of watched memory, and the line per step.
- **FR-006**: The trace MUST come to the page as data of a fixed form, checked by the server, and be drawn by KataLab's building blocks.
- **FR-007**: "Show the assembly" MUST run the compiler only, never the program, and MUST use the same commands and flags as the run of the exercise, with the optimization level as the only choice.

**Editor**

- **FR-008**: The editor MUST offer colours for assembly, and the stepper MUST work by keyboard and at 360 pixels.

### Key Entities

- **Course** (spec 002) of language "assembly".
- **Trace**: per step the line, registers, flags and changed memory; belongs to one run and is not stored after the page is closed.
- **Assembly view**: source, optimization level, instructions with their source lines.

## How it looks

- **The exercise page** is that of spec 002. After a run, the result panel gets a tab "Steps"; it shows registers in a compact grid, flags as small lamps, the stack as a column growing downward, with back, forward and a slider for the step.
- **"Show the assembly"** splits the editor in two: source on the left, assembly on the right, linked lines in the colour of the tutor's marks.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A learner who knows C but no assembly solves the first ten exercises within an hour.
- **SC-002**: A run with a trace of 10,000 steps ends within 3 seconds, and stepping through it reacts within 50 ms.
- **SC-003**: "Show the assembly" appears within 2 seconds for every exercise of Clings and Rustlings.
- **SC-004**: None of the hostile programs in assembly escapes or exhausts the machine.

## Decisions

Jean chose the recommended answer to all of them (2026-12-17).

| Question | Recommended | Instead |
|---|---|---|
| Architecture | x86-64: runs natively on the runner, and is what the compilers of the other courses produce there | ARM64 or RISC-V: cleaner to learn, but needs an emulator and does not match "Show the assembly" |
| Syntax | Intel syntax (as in most books and in the manuals of Intel and AMD) | AT&T, the default of GNU tools |
| Order with the other specs | after For You and algorithms, before or with system design; "Show the assembly" (story 3) can come early, as it helps the existing courses | as the second spec, right after For You |
| Exercises | written by Claude, Jean reviews the first wave | an existing open collection, if one with a fitting licence exists |

## Assumptions

- The assembler and linker of the existing compiler suite in the sandbox are enough; no new large tool is needed for x86-64.
- Single-stepping works under gVisor; the plan proves it first. If it does not, the trace is made by an emulator of x86-64 inside the sandbox instead.
- The runner machine is x86-64.

### Order of building

1. Story 1 with the first 15 exercises, and story 3.
2. Story 2 (stepper), then the rest of the first wave.
3. Story 4; story 5 later.

### Later, not here

- ARM64 and RISC-V (story 5).
- Microcontroller assembly beside the explainer on C on a microcontroller.
- SIMD exercises.

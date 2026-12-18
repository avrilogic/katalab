# Tasks: Assembly

## Step 1: write assembly and run it, show the assembly (stories 1 and 3)

- [X] T001 Prove single-stepping under gVisor (plan.md, 2026-12-18)
- [X] T002 `asmrun` in the sandbox image: run under ptrace, crash with signal, address, line; compare expected exit code and output
- [X] T003 Language `asm` in `check` with its commands; tests of the commands
- [X] T004 Hostile programs in assembly
- [X] T005 Concepts of assembly in `concepts.json`; content package `backend/asm` with loader and content test
- [X] T006 The first 15 exercises; test with the runner: solution passes, starter fails
- [X] T007 Course, run and practice catalogues; the course offered once a runner names `asm`
- [X] T008 Editor colours for assembly
- [X] T009 Contract and runner: `assembly` in the check, `RunService.ShowAssembly`
- [X] T010 Listing parser in the web app with tests; "Show the assembly" on C and Rust exercises with linked lines and the level
- [X] T011 API and browser tests for the scenarios of stories 1 and 3; SC-003 timed
- [X] T012 Documentation: runner.md, a page for the course, architecture
- [X] T013 Roll out the runner image, then live (sha-e669b12 on VM 103, app d05d0fc, 2026-12-18)
- [ ] T013a The tutor on "Show the assembly": explain an instruction with source and listing (story 3, scenario 4)

## Step 2: the stepper and the rest of the first wave (story 2)

- [X] T014 Trace in `asmrun`: 5,000 steps (plan: why not 10,000) in the learner's code, deltas, lines; budget and form check
- [X] T015 Contract: trace in the run result; check of its form in the backend
- [X] T016 Stepper on the exercise page: registers, flags, stack, views, keys, 360 pixels
- [X] T017 The other 25 exercises of the first wave
- [X] T018 API and browser tests for story 2; SC-002 measured
- [ ] T019 Runner image, then live

## Step 3: explainers (story 4)

- [X] T020 Explainers: registers, stack frame, calling convention, two's complement and flags, addressing, a system call; linked both ways
- [X] T021 Browser tests, then live

## Added on 2026-12-18 (Jean)

- [X] T022 Reference explainer "Which registers and instructions does each platform have?": x86-64, ARM64 and RISC-V side by side, roles of the registers, common operations, three functions compiled for each; linked from the lessons, the explainers of registers, calls and system calls, and the concept map

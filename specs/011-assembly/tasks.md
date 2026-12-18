# Tasks: Assembly

## Step 1: write assembly and run it, show the assembly (stories 1 and 3)

- [X] T001 Prove single-stepping under gVisor (plan.md, 2026-12-18)
- [ ] T002 `asmrun` in the sandbox image: run under ptrace, crash with signal, address, line; compare expected exit code and output
- [ ] T003 Language `asm` in `check` with its commands; tests of the commands
- [ ] T004 Hostile programs in assembly
- [ ] T005 Concepts of assembly in `concepts.json`; content package `backend/asm` with loader and content test
- [ ] T006 The first 15 exercises; test with the runner: solution passes, starter fails
- [ ] T007 Course, run and practice catalogues; the course offered once a runner names `asm`
- [ ] T008 Editor colours for assembly
- [ ] T009 Contract and runner: `assembly` in the check, `RunService.ShowAssembly`
- [ ] T010 Listing parser in the web app with tests; "Show the assembly" on C and Rust exercises with linked lines and the level
- [ ] T011 API and browser tests for the scenarios of stories 1 and 3; SC-003 timed
- [ ] T012 Documentation: runner.md, a page for the course, architecture
- [ ] T013 Roll out the runner image, then live

## Step 2: the stepper and the rest of the first wave (story 2)

- [ ] T014 Trace in `asmrun`: 10,000 steps in the learner's code, deltas, lines; budget and form check
- [ ] T015 Contract: trace in the run result; check of its form in the backend
- [ ] T016 Stepper on the exercise page: registers, flags, stack, views, keys, 360 pixels
- [ ] T017 The other 25 exercises of the first wave
- [ ] T018 API and browser tests for story 2; SC-002 measured
- [ ] T019 Runner image, then live

## Step 3: explainers (story 4)

- [ ] T020 Explainers: registers, stack frame, calling convention, two's complement and flags, addressing, a system call; linked both ways
- [ ] T021 Browser tests, then live

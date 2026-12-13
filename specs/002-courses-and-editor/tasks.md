# Tasks: Courses and Editor

**Input**: [plan.md](plan.md), [spec.md](spec.md)

## Phase 1: Exercises

- [x] T001 [US1] `scripts/exercises.py`, all 175 exercises in `backend/exercises/`, package `exercises` that reads them
- [x] T002 [US1] Runner: input files, `relax`, `tokio`; every exercise checked (SC-003)

## Phase 2: Backend

- [x] T003 Remove the module `notice` (contract, backend, web app, settings, tests)
- [x] T004 [US2] Core `course`: aggregate `Work`, use cases, tests
- [x] T005 [US2] Table `works`, store, test that nobody reaches another account's work
- [x] T006 [US1] [US4] [US5] `course.proto`, handler; `run` reports what is solved
- [x] T007 API tests for saving, conflict, progress, solution, strangers

## Phase 3: Web app

- [x] T008 Logic with unit tests: saving, shortcuts, terminal colours, line numbers in messages
- [x] T009 [US1] Exercise page: introduction, Monaco, run, result, markers
- [x] T010 [US3] Sidebar, search, shortcuts, loading ahead
- [x] T011 [US4] Start page and course page
- [x] T012 [US5] Hint, solution next to one's own code
- [x] T013 Backend compresses the web app's files

## Phase 4: Proof

- [x] T014 Browser tests: solve, reload, two devices, offline, ten by keyboard
- [x] T015 Sizes and times (SC-002, SC-006), documentation

## Measured on Jean's PC, 2026-12-13

| | Goal | Measured |
|---|---|---|
| switching the exercise (SC-002) | 200 ms | 17 to 29 ms |
| first visit at 10 Mbit/s (SC-006) | 3 s | 1.6 s |
| next visit (SC-006) | 1 s | 0.4 s |
| editor over the wire | | 670 KB |

SC-001 (first exercise within 2 minutes) needs people; SC-004 is covered by
the cases of `draft.svelte.ts` and the browser tests, not by 100 repetitions.

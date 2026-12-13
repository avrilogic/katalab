# Implementation Plan: Courses and Editor

**Branch**: `002-courses-and-editor` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/002-courses-and-editor/spec.md`

## Summary

A new module `course` serves the exercises and keeps what an account has typed
and solved. `run` tells it when something is solved. The web app gets a start
page, a course page and the exercise page with Monaco, whose state lives in
small classes with tests of their own.

## Technical Context

**Language/Version**: Go 1.27, TypeScript 6, Svelte 5, SvelteKit 3

**Primary Dependencies**: new in the web app: `monaco-editor` 0.58 (the editor
Jean asked for), `marked` (lesson introductions are Markdown). Looked up on
2026-12-13. No new one in the backend.

**Storage**: PostgreSQL, one new table `works`

**Testing**: rules and stores in Go, contract in `webui/tests/api`, the page
itself with Playwright in `webui/tests/browser`

**Performance Goals**: switch within 200 ms (neighbours are loaded ahead);
first visit within 3 s at 10 Mbit/s, so at most about 3 MB over the wire

**Scale/Scope**: 175 exercises, 2 courses, 4 pages

## Constitution Check

| Principle | Result |
|---|---|
| I. Simple | one module, one table. Two dependencies in the web app, named above |
| II. Core | `Work` is the aggregate: saving against a version, solving once, what counts as started. `run` does not know `course`; it has a port `Recorder`, connected in the wiring |
| III. Contract | `CourseService` in `proto/katalab/v1/course.proto` |
| IV. Nothing trusted | solved is set by the backend only; solutions only after solving; every store method filters by the account |
| V. Real tests | real PostgreSQL, real runner, real browser |
| VII. Hostile code | input files and compiler settings come from the exercise, not from the learner; the runner accepts only settings it knows. Output is shown as text |

## Design

**Exercises.** `scripts/exercises.py` takes fixed commits of both collections
and writes `backend/exercises/<course>/`: `course.json` (order, hints, how to
check), the sources, solutions and introductions, unchanged. The package
`exercises` reads every folder with a `course.json`, so a further course is
only files (FR-014). Ids look like `rustlings/if1` and
`clings/11_pointers/deref`, and stay when a collection is updated.

**Runner.** Two additions to its contract: input files next to the source, and
`relax`, a list of warnings to ignore out of a fixed set. The prebuilt `tokio`
is offered to every Rust build. Source and files go in as one archive through
standard input.

**Work.**

| Column | |
|---|---|
| account_id, exercise_id | primary key |
| source | the current code |
| version | grows with every saved change of the source; 0 is the original |
| changed_at | for "Continue" |
| solved_at | first success; never cleared |

States: *untouched* (no row, or the original source), *started*, *solved*.
Reset is saving the original. A save names the version it is based on; if the
stored one is newer, it fails with `aborted`.

**Saving in the browser.** Typed text goes into `localStorage` at once, and to
the server one second after the last key, when leaving the exercise and when
the page is hidden. What is only in `localStorage` is sent at the next visit.
Is the server's version newer by then, the learner chooses.

**Editor.** One Monaco model and view state per exercise stay alive while the
page is open, so undo and cursor survive switching. Only the languages Rust
and C are loaded. The editor takes its colours from the theme's light or dark
side.

**Shortcuts.** `Ctrl+Enter` run; `Alt+J`/`Alt+K` next and previous; `Alt+N`
next unsolved; `Alt+P` search; `Alt+I` hint; `Alt+B` sidebar; `Alt+R` reset;
`Alt+H` list of shortcuts. Recognised by key position, so they work on German
and Mac keyboards.

**Guests (spec 003)** need a second line and an estimate. Nothing here stands
in the way: `course` and `run` only know an actor.

## Project Structure

```text
scripts/exercises.py
proto/katalab/v1/course.proto
backend/exercises/{rustlings,clings}/
backend/internal/course/{,pg,rpc,catalogue}
backend/internal/platform/db/migrations/0002_works.sql
webui/src/lib/learn/                 # work, shortcuts, ansi, messages, editor
webui/src/routes/                    # start, [course], [course]/[...exercise]
webui/tests/api/course.test.ts
webui/tests/browser/
```

## Risks

- **Size of Monaco:** without care it is 80 MB on disk and several MB over the
  wire. Only its core and two grammars are imported, it is loaded when an
  exercise opens, and the backend has to compress what it serves.
- **Licence of Clings:** "MIT License." in the README without a licence file.
  It is named on the course page; a short question to the author would settle
  it before KataLab is public.

## Complexity Tracking

Nothing deviates from the constitution.

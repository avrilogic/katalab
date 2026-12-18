# Tasks: System Design

## Step 1: lessons and quick checks (stories 1 and 2)

- [X] T001 Concepts of the area *System design* in `concepts.json`
- [X] T002 Content package `backend/design`: course, lessons with checks; test that every lesson is complete and names known concepts
- [X] T003 Check rule in the core (`course/check.go`) with tests of every kind, right and wrong
- [X] T004 Contract: course kind `design`, `Exercise.lesson`, `ExerciseSummary.item`, `CompleteLesson`; catalogue and service; open to guests
- [X] T005 Exercise page split: `ExercisePage.svelte` for code, `LessonPage.svelte` for lessons; course page of kind `design`
- [X] T006 Check components (choice, order, estimate) with the same rule in TypeScript; completion that retries offline
- [X] T007 Lesson models and pages: 4 basics, 7 building blocks, each with a pure model and its tests
- [X] T008 API and browser tests for the scenarios of stories 1 and 2
- [X] T009 All checks of CLAUDE.md, then live

## Step 2: design tasks and the review (stories 3 and 4)

- [X] T010 Design format, diagram limits and palette; the empty design as a task's original
- [X] T011 Tasks in `backend/design/tasks`: link shortener, rate limiter, key-value store, notification system, with rubric and example design; content test
- [X] T012 Contract: `Exercise.task`, `TickDesign`, `GetDesignExample`; tutor place `design_review`, `TutorMessage.review`, `review_lost`, `diagram`, `review_weight`
- [X] T013 Tutor: function "Review my design", rules for design tasks, the submission as text, parse of `review` and `diagram` blocks, weight in the limits (migration), `CanReview`; tests
- [X] T014 Wiring: a full review solves the task; the tick only when the tutor cannot review
- [X] T015 Diagram editor: palette, drag, arrows, keyboard, panel, text version, 360 pixels
- [X] T016 Task page: steps beside the canvas, submit, review list, tutor conversation, diagram difference to take over, rubric and example without the tutor
- [X] T017 Admin: weight of a review in the tutor settings
- [X] T018 API and browser tests for the scenarios of stories 3 and 4
- [X] T019 All checks of CLAUDE.md, then live (a3c830d, 2026-12-18, steps 1 and 2 together)

## Added on 2026-12-18 (Jean)

- [X] T021 Order checks: where it starts stands above the list, only steps are ordered (growing service, load balancer)
- [X] T022 The estimate of the busy server: the formula as a fraction, why it grows, the calculation after checking
- [X] T023 Formulas rendered by KaTeX before the build: lessons, quick checks, problems, explainers

## Measured

- [X] T020 SC-003 on the public instance, 2026-12-18: Admin → Tutor had no model for "Review my design" and "What should I work on?", so neither was offered; on Jean's word claude-sonnet-5-5 and claude-haiku-5-5 were set. One real review of the link shortener, as a member, with a deliberately incomplete design (requirements, estimates and interface; four boxes): first words after 0.79 s, the whole review after 5.1 s, 0.0117 USD. Eight rubric points came back (six must-haves partly or missing), so the task stayed unsolved, as intended. SC-003 (below 0.05 USD, writing within 5 s) holds.

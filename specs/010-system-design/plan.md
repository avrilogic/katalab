# Implementation Plan: System Design

**Branch**: `010-system-design` | **Date**: 2026-12-17 | **Spec**: [spec.md](spec.md)

This plan covers steps 1 and 2 of the spec's order of building: lessons with
quick checks (stories 1 and 2), then design tasks with the diagram and the
tutor's review (stories 3 and 4) with four tasks. Story 5 stays on the
*Later* list.

## The shape in one picture

```mermaid
flowchart LR
    F[backend/design/<br/>course.json, lessons/*.json,<br/>tasks/*.json] --> CAT[course catalogue:<br/>course of kind 'design']
    CAT --> L[lesson: model in the browser,<br/>checks with their answers]
    CAT --> T[task: product, requirements,<br/>steps, limits, rubric, example]
    L -- all checks right --> CL[CompleteLesson:<br/>the server checks again, solves]
    T -- typed and drawn --> W[SaveWork: the design<br/>is the work's text, as JSON]
    W -- submitted --> R[tutor function<br/>'design-review']
    R -- one entry per rubric point,<br/>checked by the server --> M[message in the<br/>task's conversation]
    R -- all must-haves covered --> S[course: solved]
    T -- tutor off, a limit, a guest --> X[rubric and example,<br/>then the learner's own tick]
```

## Decisions

**One course, two kinds of entry.** The course `system-design` has the kind
`design`. Its lessons in the sense of `course.Lesson` are the four parts of
FR-001 (basics, building blocks, classic designs, advanced designs); its
entries are lessons or tasks (`ExerciseSummary.item`). Both are exercises for
works, progress, belts, For You and the concept map, so nothing of that is
built again.

**A design is the text of a work.** Steps and diagram are one JSON document
(`webui/src/lib/design/work.ts`, format below) kept as the work's source. So
saving against a version, `localStorage` while offline, the live sync with
its conflict dialog (spec 002 FR-005, spec 007) and the copy of a guest all
work as they do for code, with no new table and no new store. The original
source of a task is the empty design, so "untouched" means what it means
elsewhere. 64 KiB is far more than a diagram of 30 boxes needs.

```json
{"v":1,
 "steps":{"requirements":"…","estimates":"…","api":"…","data":"…","deep":"…","tradeoffs":"…"},
 "diagram":{"boxes":[{"id":"b1","kind":"load_balancer","label":"LB","x":200,"y":120}],
            "arrows":[{"from":"b1","to":"b2","label":"HTTPS"}]}}
```

A box may carry `db` (the kind of a database: `relational`, `key_value`,
`document`, `wide_column`, `graph`, `time_series`) and the numbers
`capacity` (requests a second) and `latency` (ms) that story 5 will use.

**Checks are checked twice.** A lesson's checks come to the page with their
answers, so the page answers at once and also without a connection
(SC-004). When all are right, the page calls `CompleteLesson` with the
answers; the core checks them again (`course/check.go`) and solves the
lesson. Without a connection the page tries again when it is back. Kinds:
`choice` (one of a few, each with its explanation), `order` (bring items
into order), `estimate` (a number within a factor of the answer, with the
worked calculation shown either way).

**The lesson's model lives in the web app.** Every lesson has a component in
`webui/src/lib/design/lessons/` and a pure model with tests beside it, as the
explainers of spec 005 do: a question, a model in an interesting state,
controls (`Choice`, at most a handful), the rule at the end. The text that
frames it (question, summary, rule, checks) is in the lesson's JSON in the
backend, so the tutor and the course know it too.

**The review is a tutor function.** A new place `design_review` and a
built-in function "Review my design" with its own instructions, models,
length and limits (FR-006). It gets the task, the rubric and the submission
as text, nothing about the person. Its answer carries one fenced block
`review` with an entry per rubric point (`covered`, `partly`, `missing`, one
or two sentences); `parts.go` checks it against the rubric: every point once,
known states, short texts. Anything else is dropped and the page says that
the review did not come in a usable form (FR-007). A valid review whose
must-haves are all covered tells the wiring, which solves the work in
`course` (story 4.2). The review is a message of the task's conversation, so
"ask about a point" (4.3) is the next question there, and it is kept as long
as conversations are (30 days); the solved state stays.

**Diagram changes are data too.** In answers about a design task, the review
and "Ask" may add a fenced block `diagram` with a whole new diagram. The
server checks it like a learner's (kinds of the palette, limits of the task,
arrows between existing boxes); the page shows what it adds, removes and
renames, and the learner takes it over or not (4.4), as one step.

**A review counts more.** `tutor_usage` gets a `weight`; the limits per
minute and day add weights instead of counting rows. An admin sets the
weight of a review in the tutor's settings (FR-009, default 3).

**Without the tutor.** Guests, a tutor that is off or does not offer the
review, and a learner whose daily limit is reached submit to see the rubric
and the example design; then their own tick counts (4.5). The server allows
`TickDesign` only then (`tutor.Service.CanReview`, wired into `course`). The
example (FR-008) goes to the page only with `GetDesignExample`, which needs a
solved task or a submission that is not empty in the same call.

**Who may call.** `CompleteLesson`, `GetDesignExample` and `TickDesign` are
open to guests like running code is, and like a run, the first of them makes
the guest's cookie: a guest's lessons and tasks count like their exercises.
Reviews are for members (decision of the spec).

**The diagram editor** (`webui/src/lib/design/Diagram.svelte`) is SVG drawn
by KataLab's own components, never markup from data (FR-004): boxes are
rounded cards with an icon of their kind and their label, arrows soft cubic
curves from edge to edge with their label in the middle. Mouse and touch
drag boxes (pointer events) and draw an arrow from a box's handle to another
box; the keyboard reaches every box (Tab), moves it (arrows, Shift for
larger steps), and the panel beside it edits label, kind, numbers, arrows and
deletes. The text version lists boxes and arrows for screen readers and is
what the tutor reads. At 360 pixels the canvas scales and the panel goes
below.

## Content

All written for KataLab (FR-002); the course page names the books of Alex Xu
as further reading, nothing else of them. Every entry names its concepts
(FR-003) in a new area *System design* of `concepts.json`.

| Part | Entries |
|---|---|
| Basics | From one server to many · Estimates on the back of an envelope · Where the time goes (latency) · How to approach a design |
| Building blocks | Load balancers · Caching · CDNs · Replication and partitions · Consistent hashing · Queues · Rate limiting |
| Classic designs | A link shortener · A rate limiter as a service · A key-value store · A notification system (step 2) |

## Contract

- `CourseService`: `CompleteLesson`, `TickDesign`, `GetDesignExample`;
  `Exercise.lesson` (question, summary, rule, intro, checks) and
  `Exercise.task` (product, requirements, steps, limits, rubric without the
  example); `ExerciseSummary.item`.
- `TutorService`: place `TUTOR_PLACE_DESIGN_REVIEW`; `TutorMessage.review`,
  `review_lost`, `diagram`.
- `TutorAdminService`: `review_weight` in the settings.

## Tests

- Core: every check kind right and wrong, at the edges of the range;
  completing with a wrong answer solves nothing; the tick only when the tutor
  cannot review; the review's parse with hostile and broken blocks; the
  weight in the limits.
- Content: every lesson and task is complete, names known concepts, a rubric
  has must-haves, every rubric pointer leads to a lesson, every example
  design fits its own limits.
- Web app: the models of every lesson (pure functions), the check rule, the
  design format and its diff.
- API (`webui/tests/api/design.test.ts`): every acceptance scenario of
  stories 2 to 4 through the contract, with the fake model of the tutor
  tests.
- Browser (`webui/tests/browser/system-design.test.ts`): stories 1 to 4,
  the diagram by keyboard, in both modes and at 360 pixels, axe.

## Complexity Tracking

None. No new module or table of its own: the design rides on `works`, the
review on the tutor's messages.

One development dependency, added on 2026-12-18 on Jean's wish: KaTeX 0.19
renders the formulas of lessons, problems and explainers before the app is
built, because "20 ms ÷ (1 − busy)" was misread as a plus. Why KaTeX and not
MathJax: [docu/formulas.md](../../docu/formulas.md).

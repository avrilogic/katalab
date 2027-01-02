# System design

The course of [spec 010](../specs/010-system-design/spec.md): lessons with a
model to play with and quick checks, and design tasks that the tutor reviews.
No code runs here.

```mermaid
flowchart LR
    C[backend/design/course.json<br/>parts and their entries] --> L[lessons/&lt;id&gt;.json<br/>question, rule, checks]
    C --> T[tasks/&lt;id&gt;.json<br/>product, requirements,<br/>rubric, example]
    L --> M[webui/src/lib/design/lessons/<br/>the model of each lesson]
    T --> W[the work's text:<br/>steps and diagram as JSON]
    W --> R[tutor function<br/>design-review]
```

**Every text, number and task is written for KataLab** (FR-002). The topics
follow the two volumes of *System Design Interview* by Alex Xu as a list of
what matters; nothing of them is copied, paraphrased or redrawn. The course
page names the books as further reading.

## A lesson

| File | Holds |
|---|---|
| `backend/design/lessons/<id>.json` | title, question, summary, the rule to remember, 1 to 3 concepts of the area *design*, at least 3 checks |
| `backend/design/lessons/<id>.md` | optional text below the rule |
| `webui/src/lib/design/lessons/<id>.ts` and `.test.ts` | the pure model and its tests |
| `webui/src/lib/design/lessons/<Name>.svelte` | the model on the page; its entry in `lessons/index.ts` |

A check is a `choice` (options, each with why it is right or wrong, and the
index of the right one), an `order` (items in their right order; the page
mixes them the same way every time) or an `estimate` (a value, a factor
from 1.1 to 10 within which an answer counts, a unit and the worked
calculation). The checks go to the page with their answers, so it answers at
once and also without a connection; when all are right it calls
`CompleteLesson`, and the core (`backend/crates/core/src/course/check.rs`) checks
every answer again before the lesson counts as done.

The models follow the explainers of spec 005: an interesting state when the
page opens, a handful of `Choice` controls, the state in the address
(`chosen`, `choose` of `lib/explain/state.svelte.ts`), and every result in words as
well.

## A design task

`backend/design/tasks/<id>.json`: title, summary, product (Markdown), the
functional and non-functional requirements, a prompt for each of the fixed
steps (`backend/crates/core/src/course`), the limits of the diagram, concepts, the rubric
(points with `must`, and the lesson that explains each) and an example design
in the form of a work's text. The tests of `backend/crates/content` hold all of
it to account, also that the example fits its own limits.

The learner's design is the text of the work (`webui/src/lib/design/work.ts`):

```json
{"v":1,"steps":{"requirements":"…"},"diagram":{"boxes":[{"id":"b1","kind":"cache","label":"Cache","x":300,"y":60}],"arrows":[{"from":"b1","to":"b2","label":"reads"}]}}
```

So it is saved against a version, kept in `localStorage`, synced to the other
pages of the account and kept in the browser of a guest like code. The kinds
of boxes are a fixed palette (`work.ts`, and the tutor in the core); a database may
name its kind. `readDesign` reads only what fits, so nothing odd from the
store, another device or the tutor reaches the canvas, and the canvas is drawn
by `Diagram.svelte` alone.

**Who sees what.** `GetExercise` carries product, requirements, steps and
limits, never the rubric or the example. `GetDesignExample` returns both once
the task is done, or with a design that is not empty in the same call
(FR-008).

## The review

```mermaid
sequenceDiagram
    participant P as Task page
    participant T as tutor
    participant M as Model
    participant C as course
    P->>T: AskTutor(design-review, design as JSON)
    T->>M: rules for design, rubric, the design as text
    M-->>T: words and a block "review"
    T->>T: one entry per rubric point? known states? short texts?
    T-->>P: review, or review_lost
    T->>C: every must-have covered: solved
```

The function "Review my design" (place `design_review`) has its own
instructions, models, length and limits like every function
([tutor.md](tutor.md)). A review counts as as many questions as *Admin*,
*Tutor*, *A design review counts as* says (FR-009, default 3). A review is a
message of the task's conversation, so the learner asks about a point in the
same place. In answers about a design, the review and *Ask* may add a block
`diagram` with a whole diagram; the page shows what it adds, changes and
removes, and takes it over or back as one step.

**Without the tutor** (a guest, the tutor off, the review not offered, or the
daily limit reached) "Submit and compare" shows the rubric and the example,
and `TickDesign` counts the learner's own tick. The server allows the tick
only when `tutor::Service::can_review` says no; a task that is done stays done.

## Adding

- A lesson: its files as above and its id in a part of `course.json`.
- A task: its file and its id in a part of `course.json`; every rubric point
  names a lesson of the course.
- An id never changes: saved work hangs on it.

## Later

Load simulation of the learner's diagram (story 5; boxes already keep
`capacity` and `latency`), further tasks, peer review, mock interviews.

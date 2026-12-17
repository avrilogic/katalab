# Implementation Plan: For You

**Branch**: `008-for-you` | **Date**: 2026-12-17 | **Spec**: [spec.md](spec.md)

This plan covers step 1 of the spec's order of building: stories 1 and 2
(concepts, tags, the concept map). Sliders and today's list (3, 4), reviews
(5), the tutor (6) and the streak (7) get their part here when their turn
comes.

## Summary

The concepts and the tags are files beside the exercises and are part of the
catalogue that `CourseService` already serves to everybody. A new module
`practice` records what a member does (runs, hints, tutor questions, resets)
and computes the concept map from it with one pure function. Nothing derived is
stored.

```mermaid
flowchart LR
    F[backend/exercises/<br/>concepts.json, tags/*.json] --> CAT[catalogue]
    CAT --> CO[course<br/>ListCourses: concepts and tags]
    RU[run] -- Ran: passed or not --> W{{wiring}}
    W -- solved --> CO
    W -- run --> PR[practice]
    TU[tutor] -- a question was paid for --> PR
    PAGE[exercise page] -- NoteHint --> PR
    CO -. solved before .-> PR
    PR --> MAP[GetConceptMap:<br/>Map&#40;actions, tags, now&#41;]
```

## Technical Context

**Primary Dependencies**: none new.

**Storage**: PostgreSQL, migration `0007_practice.sql`: one table of actions.

**Testing**: the level rule as plain tests, also the scenario of story 2;
the tag files by a test of the `exercises` package; the store against
PostgreSQL with the test that nobody reaches another account's actions; the
stories through the contract (`webui/tests/api/practice.test.ts`) and in a
browser (`webui/tests/browser/concepts.test.ts`).

## Constitution Check

| Principle | Result |
|---|---|
| I. Simple | one table, one pure function, no stored levels, no job that recomputes |
| II. Core without technology | `practice` has ports for actions, catalogue and solved exercises; the modules learn of each other only in the wiring |
| III. Contract | `practice.proto`; `course.proto` gains fields only |
| IV. Nothing is trusted | the page can note a hint, nothing else; runs and questions are recorded by the backend itself |
| V. Real tests | as above |

No deviation.

## Design

**Concepts and tags are catalogue.** `backend/exercises/concepts.json` holds
the areas and the concepts in their order; `backend/exercises/tags/<course>.json`
maps an exercise to one to three concepts, the first being the main one. They
are outside the course folders, which `scripts/exercises.py` writes anew. A
course without a tag file still loads (FR-003). Explainers name their concepts
in `webui/src/lib/explain/explainers.ts`, next to the lessons they already
name; a unit test checks the ids against `concepts.json`.

`ListCourses` returns areas and concepts, and each exercise its concepts. So
the concept pages are a filter of what the course page already has, for guests
too; their state comes from the same answer. Only the map, which is about the
person, is for members.

**Actions.** One row per thing a member did: `run_passed`, `run_failed`,
`hint`, `tutor`, `reset` (with a concept, or none for the whole map). Guests
leave none. The run module tells its `Recorder` about every finished run, not
only about successes; the wiring passes a success to `course` and every run to
`practice`. A failure to record an action is logged and does not fail the run.
A tutor question counts once it is paid for, the same moment it is kept; its
text is not recorded. The hint is noted by the page when it is opened.

Exercises solved before this feature have no runs. The port `Progress` gives
the time of each solved exercise; one without runs counts as "solved before
KataLab counted attempts", with less weight.

**The rule** (`practice/level.go`, FR-005). For each exercise a score and a
weight:

| What happened on the exercise | Score | Weight |
|---|---|---|
| solved at the first run | 1.0 | 1 |
| solved at run *n* | 1.0 − 0.15·(*n*−1), at least 0.3 | 1 |
| … minus 0.15 if the hint was opened before, 0.1 per tutor question (at most 0.3) | | |
| not solved after *f* failed runs | 0 | min(*f*, 3) / 3 |
| solved before attempts were counted | 0.7 | 0.5 |

A tag that is not the main one halves the weight. The level is the weighted
mean; the certainty grows with the sum of weights (low below 1.5, medium below
3, high from 3). A concept not practised for 21 days is fading: its value
sinks by a fifth per 30 days more, to at most 40 % less. Words: *new* without
evidence, *learning* below 0.6, *solid* below 0.85, *mastered* from there,
and only with high certainty. A reset of a concept drops everything before it
for that concept; a reset without a concept for all. Solved stays solved.

The reasons are made from the same counts ("Solved 4 of 5 at the first try",
"Opened the hint on 1", "Asked the tutor 2 times", "Not solved yet: 1 after
4 failed runs", "Last practice 30 days ago"). Dates are said as days ago, so
the core needs no time zone.

**Where to gain most** (story 2, scenario 4): the three touched concepts with
the largest gap between importance and level. Until story 3 brings the sliders,
every area has the middle importance; the function already takes them.

**Pages.** `/concepts` is the map for members (areas as groups, a bar per
concept with its level in words, fading ones paler, "Where can I gain most?")
and the list of concepts with an invitation for guests. `/concepts/<id>`
shows the explanation, the explainers and the exercises of every course with
their state; for a member also the level with its reasons and "Start this
concept again". The exercise page lists the concepts of the exercise as
links. "Concepts" is a new entry of the navigation; "For you" takes the first
place when story 4 comes.

**Privacy.** The privacy notice is the operator's text (`KATALAB_LEGAL_DIR`).
The sentence of FR-015 is drafted in [privacy-draft.md](privacy-draft.md) and
waits for Jean.

## Project Structure

```text
backend/exercises/concepts.json, tags/{rustlings,clings}.json
backend/exercises/exercises.go            (Concepts, Tags)
proto/katalab/v1/course.proto             (areas, concepts, tags)
proto/katalab/v1/practice.proto
backend/internal/practice/{level,ports,service}.go
backend/internal/practice/{pg,rpc,catalogue}/
backend/internal/platform/db/migrations/0007_practice.sql
backend/internal/run/run.go               (Recorder.Ran)
backend/internal/tutor/service.go         (Counted)
backend/internal/server/server.go         (wiring)
webui/src/lib/practice/
webui/src/routes/concepts/
docu/practice.md
```

## Step 2: what matters, and today's list (stories 3 and 4)

**Profile** (`practice/profile.go`): importance per area from 0 ("not at
all") to 4 ("very"), 10, 20 or 40 minutes a day, the language (Rust, C or
both), the streak (stored for story 7, not used yet). The profile checks itself;
it is saved against its version. An area without concepts has no slider, so
algorithms and system design appear with specs 009 and 010; language basics
gets one like every other area. Until a member has answered or skipped the three
questions, every area is in the middle, both languages, 20 minutes.

**Explainer tags move to the backend.** Today's list needs them, so they live in
`backend/exercises/explainers.json` and come with `ListCourses`;
`explainers.ts` keeps the texts. A unit test checks that both name the same
explainers.

**The list is made by a rule** (`practice/today.go`, FR-008), from the
profile, the map, the exercises in course order with what is solved, and the
explainers. In this order, each candidate once:

| Kind | Which | Reason, for example |
|---|---|---|
| start | nothing known yet: the first exercises of the chosen language and one explainer about them | "A good place to start in Rustlings." |
| path | the next unsolved exercise of each course in the chosen language, after the last solved one | "The next step in Rustlings." |
| gap | for each concept of "where to gain most", its first unsolved exercise | "Lifetimes is where you can gain most: not solved yet: 1 exercise, after 3 failed runs." |
| explain | an explainer about the weakest important concept | "Lifetimes is still weak; this page shows it step by step." |
| stretch | the furthest unsolved exercise of a concept the learner is solid in | "You are solid in ownership; this one goes further." |

Nothing of an area that does not matter at all. An exercise counts 4 minutes, a
quiz 10, an explainer 6. Candidates are taken while there are fewer than three
or while they fit into the time, at most six; so the sum is within one entry of
the time (FR-010). "One more" takes the next candidate that is not on the list.

**The day** (`practice/day.go`) is an aggregate: the entries of one account on
one day, saved against a version. "Not now" and "too easy" take an open entry
off the list; "too easy" on an exercise also records an action `too_easy`,
which the rule counts like a solution at the first try. An exercise entry is
done once the exercise is solved; an explainer entry once it was opened from the
list. When the profile has changed since the list was made, the open entries are
chosen again, done ones stay, and the list says so (story 3, scenario 4).

The day is the learner's own: the page sends its date, and the service accepts
one within a day of the server's.

**Pages.** `/for-you` is the first entry of the navigation for members and
where signing in leads by default. A new member gets the three questions there
first, and can skip them. The sliders are on the account page under "What
matters to me". Guests see what For You is and an invitation.

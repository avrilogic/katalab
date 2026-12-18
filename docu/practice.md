# Concepts and the concept map

What [spec 008](../specs/008-for-you/spec.md) has built so far: concepts on
every exercise and explainer, a map of where a member stands, what matters to
them, a short list for each day with reviews, the tutor on For You and a quiet
streak ([plan](../specs/008-for-you/plan.md)).

## Concepts and tags

| File | Holds |
|---|---|
| `backend/exercises/concepts.json` | areas and concepts, in the order they are shown. An id never changes |
| `backend/exercises/tags/<course>.json` | exercise (its id within the course) → one to three concepts, the main one first |
| `backend/exercises/explainers.json` | the concepts of each explainer of `webui/src/lib/explain/explainers.ts`; a unit test keeps the two lists equal |

The algorithms course and the system design course name their concepts in
their own files: `backend/problems/<id>/problem.json` (the main concept is
the pattern's, in the area *Algorithms*; the others are side tags) and the
lessons and tasks in `backend/design`. The concept map counts a problem once,
whatever language it is solved in: runs of `algorithms/<id>/<language>` count
for `algorithms/<id>` (`Catalogue.CountsFor`). A lesson or a design task done
counts like a run that passed at the first try. Both courses are in no
language, so they fit every choice of language; they come after the courses
of that language in the first list. They are not brought back for reviews
yet: their pages have no review mode.

The tag files are outside the course folders on purpose: `scripts/exercises.py`
writes those anew. A new exercise without tags fails the test of the
`exercises` package; a whole course without a tag file loads and simply stays
off the map. After changing tags, write `specs/008-for-you/tags-review.md`
again so that the review table matches.

`CourseService.ListCourses` carries areas, concepts and the tags of each
exercise, for guests too. The concept pages (`/concepts/<id>`) are a filter of
that answer.

## What is recorded

```mermaid
flowchart LR
    RU[run] -- every run with a verdict --> PR[(practice_actions)]
    TU[tutor] -- a question paid for, no text --> PR
    PG[exercise page] -- hint opened --> PR
    MAP[concept map] -- reset --> PR
    PR --> RULE["practice.Map(actions, solved, tags, now)"]
    W[(works: solved_at)] --> RULE
```

Only for members; guests leave no actions. Nothing derived is stored, so a
change of the tags or of the rule applies to everybody's whole history at the
next look. The actions go with the account when it is deleted.

## The rule

`backend/internal/practice/level.go`, with its numbers in
[plan.md](../specs/008-for-you/plan.md#design). In short: each exercise scores
by the run that solved it (first try 1.0, minus 0.15 per further run, hint and
tutor questions cost a little), an unsolved one with failed runs scores 0,
side tags weigh half. The level is the weighted mean; certainty grows with the
evidence; after three weeks without practice the concept fades. A reset drops
everything before it for that concept. The reasons on the page are made from
the same counts.

To tune it, change the numbers and the tests in `level_test.go` together.

## What matters, and today's list

The profile (`practice/profile.go`) holds an importance from 0 to 4 per area
that has concepts, 10, 20 or 40 minutes and the language. It sits on the
account page under "What matters to me"; For You asks three questions instead
until one is saved.

Today's list (`practice/today.go`) is chosen by rules, not by a model: the
start for somebody new, the next step of each course, where to gain most, an
explainer about the weakest concept, one stretch, then further along the
courses. `Pick` sizes it to the minutes. The list of a day (`practice/day.go`,
table `practice_days`) is fixed once made: it changes when the profile does
(open entries are chosen again, with a note), when an entry is taken off, or
when the member asks for one more. "Too easy" records an action that counts like
a solution at the first try. The page sends its own date; the service accepts
one within a day of the server's.

## Reviews

`practice/review.go` computes from the actions when each solved exercise is
due again; nothing about it is stored. The intervals (default 1, 3, 7, 16, 35
days) are under Admin → Practice. A review entry opens
`/<exercise>?review=<exercise it counts for>`: the page works on the original
code in memory, and its runs carry `review_for`. The wiring then records
`review_passed` or `review_failed` and does not tell `course`, so saved work
and solved state stay as they are (FR-011). Only the first review run after a
review fell due decides.

## The tutor on For You

The built-in function "What should I work on?" sits at the place `for_you`.
Its questions go to `AskTutor` with the exercise id `for-you`; instead of an
exercise the model gets `practice.Service.Coach`: the concept map, what
matters and the latest list as text, with links to exercises, concepts and
explainers. The page shows links to those addresses only
(`webui/src/lib/tutor/text.ts`). Questions there do not count for the map.

## The streak

`practice/streak.go`: days in a row whose list was done (something done,
nothing open), one free day per week from Monday, today never breaks it. Shown
on For You unless switched off on the account page; never a mail.

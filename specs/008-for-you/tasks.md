# Tasks: For You

## Step 1: concepts, tags, the map (stories 1, 2)

- [X] T001 Concepts and areas in `backend/exercises/concepts.json`; tags for all 175 exercises in `backend/exercises/tags/`, proposed by a model; review table `tags-review.md`
- [X] T002 `exercises` reads them; test: one to three known concepts per exercise, no unknown exercise, a course without tags loads
- [X] T003 Contract: concepts and tags in `course.proto`, `practice.proto`
- [X] T004 Rule with tests: levels, certainty, fading, reasons, reset, gains, the scenario of story 2
- [X] T005 Migration and store, with the test that nobody reaches another account's actions
- [X] T006 Recording: every run (`run.Recorder.Ran`), tutor questions once paid, hints from the page; guests leave nothing
- [X] T007 `rpc` and wiring; guests are refused
- [X] T008 Pages: concept list and map, concept page, concepts on the exercise page, explainers on the concept page, navigation
- [X] T009 API tests for every acceptance scenario of stories 1 and 2; browser test of map and concept page
- [X] T010 Documentation `docu/practice.md`, architecture; draft of the privacy sentence (FR-015, Jean has to approve it)
- [X] T011 Jean reviewed the tags (`tags-review.md`, 2026-12-17)
- [X] T011a Jean approved the privacy sentence (2026-12-17); it is in `legal/privacy.md`, section 5, with the For You sentence in section 7

## Step 2: what matters, today's list (stories 3, 4)

- [X] T012 Explainer tags into `backend/exercises/explainers.json`, served with `ListCourses`; test that web app and backend name the same explainers
- [X] T013 Contract: profile, today's list, changing an entry, one more
- [X] T014 Rules with tests: profile, the choice of today's list (start, path, gap, explain, stretch, time, areas off), the day (not now, too easy, done, refresh after a new profile), too easy in the level rule
- [X] T015 Migration and store for profiles and days, with the test that nobody reaches another account's
- [X] T016 `rpc` and wiring
- [X] T017 Pages: For You with the three questions, sliders on the account page, navigation, start page after signing in
- [X] T018 API tests for every acceptance scenario of stories 3 and 4; browser test of For You

## Step 3: reviews, tutor, streak (stories 5, 6, 7)

- [X] T019 Rules with tests: review schedule, decisive runs, too easy, siblings; reviews in the level rule; the streak with its free day
- [X] T020 Contract: `review_for` on a run, review entries, streak, practice settings, place `for_you`
- [X] T021 Migration: action kinds, the exercise a review counts for, the time a list was made, practice settings
- [X] T022 Recording review runs without touching work or solved state (test: SC-005)
- [X] T023 Today's list: due reviews first, at most half the time
- [X] T024 Admin → Practice: review intervals
- [X] T025 Tutor function "What should I work on?" with the map, the profile and the list; links to KataLab only
- [X] T026 Pages: review mode of the exercise page, tutor and streak on For You, streak switch on the account page
- [X] T027 API tests for every acceptance scenario of stories 5 to 7; browser tests
- [X] T028 Privacy draft: the concept map goes to the tutor's provider when the learner asks it on For You

## Step 4: algorithms and system design (after specs 009 and 010)

- [X] T029 Concepts of the area *Algorithms*, one per pattern; the 150 problems with the pattern as main concept; the explainers of the patterns tagged with them
- [X] T030 The practice catalogue knows problems (one per problem, any language) and the lessons and tasks of system design, with minutes of their own and no reviews yet
- [X] T031 A lesson or a design task done, and a full design review, count like a passed run; a run in one language counts for the problem
- [X] T032 The first list: courses of the chosen language first, those in any language after them; rule, catalogue and API tests

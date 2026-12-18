# Feature Specification: For You

**Feature Branch**: `008-for-you`

**Created**: 2026-12-17

**Status**: Agreed by Jean (2026-12-17), with all recommended decisions

**Input**: User description: "The AI tutor could build a kind of For You page, or it is tracked somehow where one can catch up most through better concepts. Maybe one can set in the profile what matters how much, with sliders or so, and depending on that the platform tries to bring one to a level with targeted exercises."

## The idea in one picture

```mermaid
flowchart LR
    E[Exercises, problems,<br/>explainers, design tasks] -- tagged with --> C[(Concepts)]
    A[What the learner does:<br/>runs, hints, tutor questions,<br/>solved, reviews] --> M[Concept map:<br/>level and certainty per concept]
    C --> M
    P[Profile sliders:<br/>what matters how much,<br/>time per day] --> F[For You:<br/>a short list for today,<br/>each with its reason]
    M --> F
    F -- done, skipped, too easy --> A
```

KataLab keeps no hidden score of a person. Everything the For You page knows
is shown on the concept map, with the reason, and can be reset.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Concepts on everything (Priority: P1)

Every exercise, explainer and later every problem and design task names the
concepts it trains, from one shared list: ownership, borrowing, lifetimes,
pointers, memory layout, undefined behaviour, error handling, generics and
traits, iterators, concurrency, testing, and later the patterns of algorithms
and the building blocks of system design.

**Why this priority**: Without tags there is nothing to measure and nothing to choose from. They also help on their own: a learner can filter by concept.

**Independent Test**: Open "Lifetimes" in the list of concepts and find every exercise and explainer about it, in both courses.

**Acceptance Scenarios**:

1. **Given** the concept list, **When** a learner opens a concept, **Then** it shows a short explanation, the explainers and the exercises that train it, with their state.
2. **Given** an exercise, **When** it is shown, **Then** its concepts are listed and lead to the concept.
3. **Given** a concept in Rust and in C (for example pointers and references), **When** it is opened, **Then** both courses appear, so the same idea can be seen in two languages.
4. **Given** all 175 exercises, **When** the feature goes live, **Then** each has one to three concepts, one of them marked as its main one.

---

### User Story 2 - See where one stands (Priority: P1)

A concept map shows for each concept how well the learner masters it, how
sure KataLab is about that, and whether it is fading.

**Why this priority**: Asked for by Jean: "where can I catch up most". It is also what makes the choices of the For You page believable.

**Independent Test**: Solve five ownership exercises at the first try and fail three lifetime exercises several times, then open the map: ownership is strong, lifetimes weak, both with their reasons.

**Acceptance Scenarios**:

1. **Given** a member, **When** they open the map, **Then** every concept they have touched shows a level in words (new, learning, solid, mastered), its certainty, and the date of the last practice.
2. **Given** a concept, **When** the learner opens its details, **Then** they see what led to the level, in plain sentences: "solved 4 of 5 at the first try", "asked the tutor about E0106 twice".
3. **Given** a concept that has not been practised for weeks, **When** the map is shown, **Then** it is marked as fading.
4. **Given** the map, **When** the learner asks "Where can I gain most?", **Then** the three concepts are named where the gap between their level and the importance set in the profile is largest.
5. **Given** a level the learner finds wrong, **When** they reset a concept or the whole map, **Then** it starts again from their next actions; solved exercises stay solved.

---

### User Story 3 - Say what matters (Priority: P1)

In the profile, a few sliders set what matters how much, and how much time
there is.

**Why this priority**: Asked for by Jean. The same weak spot is urgent for one person and irrelevant for another.

**Independent Test**: Set "Concurrency" to high and "Algorithms" to off, and see the next For You list change accordingly.

**Acceptance Scenarios**:

1. **Given** the profile, **When** the learner opens "What matters to me", **Then** there is one slider per area (memory and ownership, error handling, concurrency, types and abstractions, algorithms, system design, low level and assembly) with five steps from "not at all" to "very", and a choice of 10, 20 or 40 minutes a day.
2. **Given** a slider at "not at all", **When** the For You list is made, **Then** nothing of that area is in it, except a review the learner asked for.
3. **Given** a new member, **When** they open For You for the first time, **Then** they are asked three short questions instead of facing the sliders (what they want, which language, how much time), and can skip them.
4. **Given** the sliders, **When** they change, **Then** the list of today changes at once and says so.

---

### User Story 4 - Today's list (Priority: P1)

The For You page shows a short list for today, sized to the time chosen,
each entry with one sentence why it is there.

**Why this priority**: This is the feature Jean asked for; stories 1 to 3 feed it.

**Independent Test**: Open For You on three days in a row and find each list different, plausible, and explained.

**Acceptance Scenarios**:

1. **Given** a member with some history, **When** they open For You, **Then** they see three to six entries: reviews that are due, the next step on their path, one stretch beyond their level, and an explainer where a concept is weak.
2. **Given** an entry, **When** it is shown, **Then** it has its reason ("You needed four runs on lifetimes on Monday"), its kind, its concepts and an estimate of minutes.
3. **Given** an entry, **When** the learner marks it "not now" or "too easy", **Then** it leaves the list, and "too easy" raises the level of its concepts.
4. **Given** the list of today, **When** everything is done, **Then** the page says so and offers one more, without pushing.
5. **Given** the same day, **When** the page is opened again or on another device, **Then** the list is the same, with what is done ticked off (spec 007).
6. **Given** nothing known about the learner yet, **When** the list is made, **Then** it starts with the first exercises of the chosen language and one explainer.

---

### User Story 5 - Come back before it fades (Priority: P2)

Concepts that were weak or have not been practised for long come back at
growing intervals: a solved exercise once more from its original code, without
losing the saved solution.

**Why this priority**: Spaced repetition is what turns "solved once" into "can do it". It needs stories 1 to 4 first.

**Independent Test**: Solve an exercise after five failed runs, and find it as a review two days later; solve it at once and find it again after about a week, then after about three weeks.

**Acceptance Scenarios**:

1. **Given** a review, **When** the learner opens it, **Then** the exercise starts from its original code in a review copy. The saved work and the solved state are not touched.
2. **Given** a review solved at the first try, **When** the next one is planned, **Then** the interval grows (about 1, 3, 7, 16, 35 days); after a failed review it starts small again.
3. **Given** a review, **When** the same concept has other exercises, **Then** a different exercise of that concept may come instead of the same one, so that nobody learns one answer by heart.
4. **Given** too many reviews due, **When** the list is made, **Then** it takes no more than half of today's time, the most important first.

---

### User Story 6 - Ask the tutor about it (Priority: P2)

The tutor can read the concept map and the sliders, and answer "What should
I work on?" or "Why is this on my list?".

**Why this priority**: Jean thought of the tutor first. It needs the map to say anything true.

**Independent Test**: Ask the tutor on the For You page what to do next, and get an answer that names the weak concepts and leads to entries of the list.

**Acceptance Scenarios**:

1. **Given** the For You page, **When** the learner asks the tutor, **Then** it gets the concept map, the sliders and today's list, and nothing else about the person.
2. **Given** an answer, **When** it suggests something, **Then** it links to exercises and explainers of KataLab; it cannot change the list or the map by itself.
3. **Given** the tutor is off or the learner has not agreed to it (spec 006, FR-018), **When** For You is shown, **Then** everything else works without it.

---

### User Story 7 - A gentle rhythm (Priority: P3)

A daily goal and a streak that forgives: "Done today", and how many days in
a row, with one free day a week that does not break it.

**Why this priority**: Jean wished for some gamification. It must stay quiet; KataLab is a place to stay, not to be nagged.

**Acceptance Scenarios**:

1. **Given** today's list done, **When** the page is shown, **Then** the day is ticked and the streak goes up.
2. **Given** a missed day, **When** it is the first one of the week, **Then** the streak holds.
3. **Given** the profile, **When** the learner switches the streak off, **Then** it is shown nowhere. No e-mail and no message is ever sent about it.

### Edge Cases

- A learner who solves everything with the model solution open: viewing the solution before solving is impossible (spec 002), so this cannot happen; after solving, it does not count as practice.
- Code pasted from elsewhere, solved at once: it counts as a first-try solution. The map is for the learner, not a certificate, so cheating only fools oneself.
- A guest: no concept map; For You shows what it is and invites to register (see Decisions).
- A concept with a single exercise: certainty stays low and the map says so.
- A new course adds concepts: the list of concepts grows, old levels stay.
- An exercise loses or gains a concept: levels are computed again from the actions, nothing is lost.
- Deleting the account deletes map, sliders and history of actions.

## Requirements *(mandatory)*

### Functional Requirements

**Concepts**

- **FR-001**: There MUST be one list of concepts, each with id, name, area, short explanation and order. Ids never change.
- **FR-002**: Every exercise MUST name one to three concepts, one as its main one; explainers MUST name theirs as well. The tags MUST be kept in files of the repo beside the exercises and reviewed by a person; a model may propose them.
- **FR-003**: A course without tags MUST still work; it simply does not appear on the map.

**Signals and levels**

- **FR-004**: The level of a concept MUST follow from recorded actions only: runs and their verdict, solved at which attempt, hints opened, tutor questions per exercise (count only, not their text), reviews, "too easy" and resets.
- **FR-005**: The rule from actions to level MUST be a plain, tested function in the core, with the same result for the same actions, and MUST include forgetting over time.
- **FR-006**: Every level MUST come with its reasons in words, made from the same actions.
- **FR-007**: A learner MUST be able to reset one concept or the whole map.

**Choosing**

- **FR-008**: Today's list MUST be made by rules, not by a model: due reviews, gap between level and importance, the next unsolved step of a course in the chosen language, one stretch. The tutor only explains it.
- **FR-009**: The list MUST be fixed for the day (in the learner's time zone) and the same on every device; it changes only when sliders change, an entry is removed, or the learner asks for more.
- **FR-010**: Each entry MUST carry its reason and estimated minutes; the sum MUST fit the time chosen within one entry.
- **FR-011**: A review MUST run on a copy and MUST NOT change saved work or solved state.
- **FR-012**: Review intervals MUST grow after success and shrink after failure; the starting values are a suggestion an admin can change.

**Data and privacy**

- **FR-013**: The map, the sliders and the history of actions MUST be visible only to the learner. Admins see numbers across everyone, not a person's map.
- **FR-014**: The history of actions MUST be part of the backup download and upload, once that exists, and MUST be deleted with the account.
- **FR-015**: The privacy notice MUST mention that KataLab derives a learning profile from practice; the text needs Jean's approval before it goes live.

### Key Entities

- **Concept**: id, name, area, explanation, order.
- **Tag**: exercise or explainer, concept, main or not.
- **Action**: account, time, exercise, kind (run passed, run failed, hint, tutor question, review passed or failed, too easy, skipped).
- **Concept level**: derived from actions; level, certainty, last practice, reasons. Nothing that cannot be computed again is stored.
- **Profile**: importance per area, minutes per day, language, streak on or off.
- **Today's list**: account, day, entries with kind, target, reason, minutes, state.
- **Review plan**: account, concept or exercise, next date, interval.

## How it looks

- **"For you"** is the first entry of the navigation for members and the start page after sign-in. Today's list is a column of cards in the style of spec 004, the time of the day at the top, done ones fade.
- **The concept map** is a page of its own: areas as groups, each concept a small bar with its level in words; fading ones are paler. No radar chart: bars read faster and work at 360 pixels.
- **The sliders** sit in the profile under "What matters to me", with a sentence under each area that says what it contains.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: For You opens within 1 second for a member with a year of history.
- **SC-002**: In a test with 10 invented learners and their histories, Jean agrees with the three weakest concepts for at least 8.
- **SC-003**: Every entry of every list names a reason that a person can check on the map.
- **SC-004**: After two months, members who use For You come back on more days a month than those who do not (measured as a sum, not per person).
- **SC-005**: A review never changes saved work or solved state (test).

## Decisions

Jean chose the recommended answer to all of them (2026-12-17).

| Question | Recommended | Instead |
|---|---|---|
| Who gets For You? | members only; guests see what it is and are invited | guests too, with map and list in the browser only |
| Who makes the list? | rules, explained by words; the tutor only comments | the model chooses: more surprising, but costs money every day and cannot be tested |
| Tags for the 175 exercises | a model proposes, Jean or an admin checks a list of all of them once | written by hand: a day of work |
| Streak | yes, quiet, with one free day a week, can be switched off | no streak at all |

## Assumptions

- The areas of the sliders include algorithms, system design and assembly, which come with specs 009 to 011. Until then they are hidden.
- The level rule starts simple (weighted recent results with decay) and is tuned with real data later.
- Nothing is sent to a provider except when the learner asks the tutor (story 6).

### Order of building

1. Stories 1 and 2: concepts, tags, the map.
2. Stories 3 and 4: sliders and today's list.
3. Story 5, then 6, then 7.

Each step can go live by itself.

### Later, not here

- Placement test at the start that sets levels at once.
- Comparison with others, leaderboards, teams.
- Exercises that the tutor writes for a weak concept.
- Reviews of problems and of system design: a review mode on their pages.

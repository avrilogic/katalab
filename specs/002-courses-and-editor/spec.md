# Feature Specification: Courses and Editor

**Feature Branch**: `002-courses-and-editor`

**Created**: 2026-12-13

**Status**: Built (2026-12-13); not deployed

**Input**: User description: "Do the Rustlings and Clings exercises in the browser, so that starting costs nothing. Monaco editor with fast switching between exercises (sidebar, shortcuts, autosave), progress display per course."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Solve an exercise in the browser (Priority: P1)

A learner opens an exercise, reads what to do, changes the code, runs it and
reads the answer next to it, until it is solved. Nothing has to be installed.

**Why this priority**: This is the moment KataLab exists for.

**Independent Test**: Sign in, open `variables1`, solve it, see "solved".

**Acceptance Scenarios**:

1. **Given** an exercise never opened before, **When** the learner opens it, **Then** they see the original source in an editor with colours for the language, the lesson's introduction, and where the exercise stands in the course.
2. **Given** changed code, **When** the learner runs it by button or shortcut, **Then** they see whether it waits (with its place in the line) or runs, and then the verdict in words with the output in its original colours.
3. **Given** a compiler message that names a line, **When** it is shown, **Then** that line is marked in the editor, and a click on the message leads there.
4. **Given** the verdict "solved", **When** it appears, **Then** the exercise counts as solved, and the next unsolved one is offered, reachable with one key.
5. **Given** a run in progress, **When** the learner runs again or opens another exercise, **Then** the old run ends and its result is not shown in the wrong place.
6. **Given** that code cannot be run at the moment, **When** the learner runs, **Then** they read why, and their code stays.

---

### User Story 2 - Nothing is ever lost (Priority: P1)

What a learner types is saved by itself. After a reload, on another device or
weeks later, they go on where they were.

**Why this priority**: Losing a solution once is enough to leave for good.

**Independent Test**: Type, close the tab without saving, open the exercise in another browser.

**Acceptance Scenarios**:

1. **Given** typed changes, **When** the learner pauses, switches the exercise or closes the tab, **Then** the changes are saved, and the page shows the state (saved, saving, not saved).
2. **Given** no connection, **When** the learner types, **Then** they are told that nothing is being saved, can go on typing, and it is saved as soon as the connection is back.
3. **Given** the same exercise open on two devices, **When** both change it, **Then** the later one is told that there is a newer version and chooses which to keep; nothing is overwritten silently.
4. **Given** a changed exercise, **When** the learner resets it, **Then** after a confirmation they have the original source again, and a solved exercise stays solved.

---

### User Story 3 - Switch fast (Priority: P1)

The learner jumps between exercises as in a good code editor, without waiting
and without the mouse.

**Why this priority**: Jean's explicit wish, and what sets KataLab apart from a terminal next to an editor.

**Independent Test**: Go through ten exercises with the keyboard only.

**Acceptance Scenarios**:

1. **Given** an open exercise, **When** the learner looks at the sidebar, **Then** they see every lesson and exercise of the course in its order, with solved, started and untouched ones told apart, and can fold lessons.
2. **Given** an open exercise, **When** the learner presses the shortcut for next or previous, **Then** that exercise is there, with the cursor in the editor.
3. **Given** the shortcut for the search, **When** the learner types a part of a name, **Then** they get matching exercises of all courses and open one with Enter.
4. **Given** a switch and back, **When** the learner returns, **Then** cursor, scroll position, undo history and the last result are as before, as long as the page stays open.
5. **Given** the shortcut for help, **When** it is pressed, **Then** all shortcuts are listed.

---

### User Story 4 - See how far I am (Priority: P2)

The start page shows the courses with progress and one button that leads to
where the learner left off.

**Why this priority**: It brings people back; solving works without it.

**Independent Test**: Solve three exercises, open the start page.

**Acceptance Scenarios**:

1. **Given** a new learner, **When** they open the start page, **Then** they see Rustlings and Clings with a description, number of exercises and "Start".
2. **Given** a learner who has begun, **When** they open it, **Then** each course shows solved and total, and "Continue" opens the exercise they worked on last, or the next unsolved one if that is solved.
3. **Given** a course, **When** the learner opens its overview, **Then** they see the progress per lesson.

---

### User Story 5 - Get unstuck (Priority: P2)

Who is stuck opens the hint. Who has solved an exercise can compare with the
model solution.

**Why this priority**: The originals have both; without a hint many stop early.

**Independent Test**: Open the hint of an unsolved exercise; try to see its solution before and after solving.

**Acceptance Scenarios**:

1. **Given** an exercise with a hint, **When** the learner asks for it, **Then** it is shown; before that it is not visible.
2. **Given** an unsolved exercise, **When** the learner looks for the model solution, **Then** they learn that it appears after solving, and the page does not contain it.
3. **Given** a solved exercise, **When** the learner opens the solution, **Then** it is shown next to their own with the differences marked.

### Edge Cases

- `intro1` is solved in its original state: running it once solves it.
- An exercise changes or disappears when a collection is updated: saved code stays, solved stays solved, the learner is offered the new original.
- The saved code is larger than the limit of a run: it is not saved, and the limit is named.
- The session ends while typing: after signing in again the typed code is still there.
- Program output with thousands of lines or odd characters does not slow down or break the page.
- Narrow screens: reading, hints and progress work; editing is possible but not optimised.
- Two tabs with the same exercise behave like two devices.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST offer two courses: all 95 exercises of Rustlings and 80 of the 81 of Clings (a-hariti), in the order of the originals, grouped into their lessons. Left out is `include_guards`: its task is to change a second file, and as published it already works.
- **FR-002**: Every exercise MUST behave as in its original, including the one with an asynchronous runtime and input files, and the seven C exercises with compiler settings of their own.
- **FR-003**: Each exercise MUST show its source, its lesson's introduction, and its hint if there is one. Rustlings has hints for its exercises; Clings has short descriptions instead.
- **FR-004**: The editor MUST offer colours for Rust and C, line numbers, undo, search, and bracket matching. Automatic completion by a language server is not part of this feature.
- **FR-005**: The system MUST save typed code automatically, per account and exercise, within 2 seconds after the last key, and MUST show the state.
- **FR-006**: The system MUST NOT overwrite a newer version silently.
- **FR-007**: An exercise becomes solved only by a verdict of a run, decided by the backend, never by the page. Solved stays solved.
- **FR-008**: A run MUST check the code as it is in the editor at that moment, and that code MUST be saved.
- **FR-009**: The learner MUST be able to reach every action of an exercise (run, next, previous, search, hint, reset, sidebar) by keyboard, with shortcuts that no common browser keeps for itself, and that are listed on the page.
- **FR-010**: Model solutions MUST only be sent to accounts that have solved the exercise.
- **FR-011**: Program output MUST be shown as text, with its colours, and MUST never be treated as part of the page.
- **FR-012**: Nobody MUST be able to see or change the code or progress of another account.
- **FR-013**: The origin and the licence of each collection MUST be named on its course page.
- **FR-014**: Adding a course in a supported language MUST be possible by adding its files, without a change to pages or database.
- **FR-015**: The example module of the template (notices) MUST be gone.

### Key Entities

- **Course**: name, description, language, origin, licence; ordered lessons.
- **Lesson**: name, introduction; ordered exercises.
- **Exercise**: id, name, original source, hint or description, how it is checked, model solution.
- **Work**: what one account has for one exercise: current code, version, when changed, when solved first.
- **Progress**: derived from Work: solved and total per lesson and course, and where to continue.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A signed-in learner solves the first exercise within 2 minutes after opening the start page for the first time.
- **SC-002**: Switching to another exercise shows its code within 200 ms, as felt by the learner, on an ordinary connection.
- **SC-003**: For all 175 exercises the model solution is "solved", and the original is not, except where the original says otherwise.
- **SC-004**: In a test with 100 interrupted sessions (tab closed, connection lost) no change older than 3 seconds is lost.
- **SC-005**: Ten exercises in a row can be opened, run and left with the keyboard only.
- **SC-006**: The exercise page is usable within 3 seconds on the first visit with 10 Mbit/s, and within 1 second on the next.

## Assumptions

- Accounts come from the template, made by an admin. Registration and Google sign-in are spec 003. Progress, first planned there, moves here, because saving and progress are the same data.
- The page is in English, like the exercises and the rule in the constitution.
- The code of the current state is kept, not a history of all attempts.
- One exercise is one file.
- Runs, limits and verdicts come from spec 001 unchanged.

### Later, not here

- Backup as download and upload, streaks, points, badges (V2).
- Practising without an account. Decided by Jean on 2026-12-13, to be specified in spec 003: guests may run code, in a second line with lower priority than members, and everybody who waits sees an estimate until the run starts.
- AI explanations, further languages, teams.

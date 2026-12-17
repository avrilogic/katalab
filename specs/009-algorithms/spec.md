# Feature Specification: Algorithms and Data Structures

**Feature Branch**: `009-algorithms`

**Created**: 2026-12-17

**Status**: Agreed by Jean (2026-12-17), with all recommended decisions

**Input**: User description: "Can we extend KataLab with NeetCode problems and exercises on algorithms and data structures, LeetCode-style problems? Go and Python would be a great addition, let's take them along right away; with these two languages we would be complete. Maybe C++ too, because it could use the same toolchain as Rust and C, but only an idea."

## The idea in one picture

```mermaid
flowchart LR
    P[Problem:<br/>own text, examples,<br/>concepts, difficulty] --> S[Starter per language:<br/>Rust, C, Go, Python, C++]
    P --> T[(Tests as data:<br/>visible examples,<br/>hidden cases,<br/>large cases for speed)]
    S -- learner's code --> R[Runner: one harness per language,<br/>same sandbox as today]
    T --> R
    R --> V[Verdict:<br/>passed, wrong answer on case n,<br/>too slow, crashed]
```

A problem is written once. Its tests are data, and each language gets a
small harness that feeds them to the learner's function.

## Where the problems come from

The **order and the patterns** follow the well-known roadmap of interview
problems (NeetCode 150): arrays and hashing, two pointers, sliding window,
stack, binary search, linked list, trees, tries, heap, backtracking, graphs,
advanced graphs, 1-D and 2-D dynamic programming, greedy, intervals, math
and geometry, bit manipulation.

**Every text, title, example and test is written for KataLab.** Statements,
examples and test data of LeetCode and NeetCode are protected and are not
copied or paraphrased. Algorithmic ideas themselves are free to use; a
classic task ("find two numbers that add up to a target") gets its own story,
own names, own examples and its own tests. Each problem says which classic
pattern it trains, so learners can find more elsewhere. This is not legal
advice; see Assumptions.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Solve a problem (Priority: P1)

A learner opens a problem, reads it, writes one function in the language of
their choice, runs the examples, and submits against hidden tests.

**Why this priority**: This is the feature; everything else builds on it.

**Independent Test**: Open a sliding-window problem in Python, pass the examples, fail a hidden case, fix it, and see it solved.

**Acceptance Scenarios**:

1. **Given** a problem, **When** it opens, **Then** it shows the statement, two or three examples with explanation, limits of the input, difficulty, concepts, and a starter with the signature in the chosen language.
2. **Given** code, **When** the learner presses "Run", **Then** the visible examples run and each shows input, expected and actual output.
3. **Given** code, **When** the learner presses "Submit", **Then** all cases run, and the verdict says how many passed. A failed hidden case says "wrong answer", "too slow", "crashed" or "out of memory", with its number, and shows its input only if it is small and marked as showable.
4. **Given** all cases passed, **When** the verdict appears, **Then** the problem is solved for this language, and the model solution and an explanation of the idea become visible.
5. **Given** a learner who wants to check an idea, **When** they enter an input of their own, **Then** their code runs on it, and the reference solution's answer is shown beside it.

---

### User Story 2 - Too slow is a verdict (Priority: P1)

A brute-force solution that is correct but too slow does not pass; the page
says why and points to the idea.

**Why this priority**: The point of these problems is the better algorithm, not any answer.

**Independent Test**: Submit a quadratic solution to a problem that needs linear time, and get "correct, but too slow on case 14 (n = 100,000)".

**Acceptance Scenarios**:

1. **Given** a problem, **When** its tests are made, **Then** they include large inputs that the intended complexity passes in every language and a naive one does not.
2. **Given** a time limit, **When** it is set, **Then** it follows from the reference solution in this language times a factor, so Python is not punished for being Python.
3. **Given** a "too slow" verdict, **When** it is shown, **Then** it names the size of the input and the complexity the problem expects.

---

### User Story 3 - Go and Python in the runner (Priority: P1)

Go and Python become languages of KataLab, with the same isolation as Rust
and C.

**Why this priority**: Jean: "with these two languages we would be complete". Most learners know one of them.

**Independent Test**: Solve the same problem in all languages; run the hostile programs of the runner in Go and Python and see each one stopped.

**Acceptance Scenarios**:

1. **Given** Go code, **When** it runs, **Then** it is built with `go vet` warnings shown, and run under the same limits as today.
2. **Given** Python code, **When** it runs, **Then** it runs with a current Python 3 and its standard library only.
3. **Given** a hostile program in Go or Python (fork bombs, endless memory, network, reading files of the host), **When** it runs, **Then** it is stopped like the ones in Rust and C.
4. **Given** the editor, **When** Go or Python is shown, **Then** it has colours, indentation and bracket matching as for Rust and C.

---

### User Story 4 - The roadmap (Priority: P1)

The patterns form a map from basics to hard topics; each pattern shows its
problems, its state, and an explanation of the pattern itself.

**Why this priority**: Without order, 150 problems are a wall.

**Independent Test**: Open the map, see which patterns are open, and finish "Two pointers" to see "Sliding window" and "Linked list" light up as recommended next.

**Acceptance Scenarios**:

1. **Given** the course, **When** it opens, **Then** it shows the patterns as a graph of prerequisites with progress per pattern. Nothing is locked; the graph only recommends.
2. **Given** a pattern, **When** it opens, **Then** it starts with a short page about the idea (when to use it, its typical shape, its complexity) and lists its problems by difficulty.
3. **Given** the belt of spec 004, **When** problems are solved, **Then** this course has its own belt; a problem counts once whatever the language.

---

### User Story 5 - See the algorithm work (Priority: P2)

For the central patterns, an explainer shows the algorithm step by step on
an input the learner can change: two pointers closing in, a window sliding,
a heap growing, a graph being searched, a table of dynamic programming
filling.

**Why this priority**: What sets KataLab apart, but the problems work without it.

**Acceptance Scenarios**:

1. **Given** a pattern with an explainer, **When** the learner changes the input, **Then** the steps change at once, in the browser, without a run.
2. **Given** a problem, **When** its pattern has an explainer, **Then** the problem links to it, and the tutor can show it (spec 006, story 3).

---

### User Story 6 - C++ (Priority: P2)

C++ as a fifth language, with `g++` from the same compiler suite as C and its
sanitizers.

**Why this priority**: Jean's idea; the toolchain is nearly there, and C++ is the language of many competitive programmers. Decided in the plan after measuring image size and time.

**Acceptance Scenarios**:

1. **Given** C++ code, **When** it runs, **Then** it is built with the current standard, warnings as errors and the sanitizers like C, and the standard library is available.

### Edge Cases

- Output of floating-point numbers: compared with a tolerance the problem names.
- Several correct answers (any order, any valid path): the problem has a checker instead of a fixed answer; checkers are written once, in Go, and run in the backend on the output only, never on code.
- The learner prints for debugging: standard output is shown, but does not disturb the comparison; the harness reads the return value.
- Endless recursion or stack overflow: "crashed", with the language's own message.
- Language-specific traps (integer overflow in C and Go, but not Python): limits are chosen so that the intended solution fits 64-bit integers; where overflow is the lesson, the problem says so.
- A problem the learner solved in Rust is opened in C: it starts from the C starter, shows "solved in Rust", and can be solved again.
- A guest: can solve problems like any exercise; the queue of spec 003 applies.

## Requirements *(mandatory)*

### Functional Requirements

**Problems**

- **FR-001**: A problem MUST consist of: id, title, statement, examples, limits, difficulty, pattern, concepts (spec 008), starter per language, tests as data, reference solution per language, explanation, and the classic pattern it trains. Ids never change.
- **FR-002**: Problems MUST be files in the repo, one folder per problem, and adding one MUST need no change to pages or database (spec 002, FR-014).
- **FR-003**: Tests MUST be language-neutral data (input, expected output or checker). Large cases MAY be made by a generator with a fixed seed, checked in as the generator, not as megabytes.
- **FR-004**: A check in CI MUST prove for every problem and language: the reference solution passes, the starter does not, and where the problem names a naive solution, that one is "too slow".
- **FR-005**: No text, example or test of LeetCode or NeetCode MUST be used. Each problem MUST be written for KataLab; the review of a new problem checks this.

**Running**

- **FR-006**: Each language MUST have one harness that reads the test data, calls the learner's function, and compares or hands the result to the checker. The learner never writes input parsing.
- **FR-007**: All cases of one submission MUST run in one sandbox, one after another, with a time limit per case and for the whole, and the run MUST stop at the first failure only for "Run", not for "Submit", so the count is right.
- **FR-008**: Hidden inputs MUST NOT reach the page, except cases marked as showable after they failed.
- **FR-009**: Go, Python and, if decided, C++ MUST run in the existing sandbox with gVisor, no network and the same limits. The hostile programs of `backend/internal/check/rpc` MUST exist in each new language.
- **FR-010**: Time limits MUST be measured per language from the reference solution and stored with the problem.

**Courses**

- **FR-011**: The algorithms course MUST be a course of a new kind ("problems") beside Rustlings and Clings, with its own belt and progress per problem.
- **FR-012**: Solved state MUST be kept per problem and language; for progress and belt a problem counts as solved if it is solved in any language.
- **FR-013**: The model solution MUST only be shown for a language in which the problem is solved (spec 002, FR-010).

### Key Entities

- **Problem**: see FR-001.
- **Test case**: input, expected output or checker, showable or hidden, size class (example, normal, large).
- **Language**: name, starter template, harness, commands, time factor.
- **Pattern**: name, explanation, prerequisites, order.
- **Work** (spec 002) grows a language: one per account, problem and language.

## How it looks

- **The problem page** is the exercise page of spec 002: statement on the right in the tab "Task", the editor on the left, with a language switch above the editor. Below the editor a panel with tabs "Examples", "My input", "Result".
- **The roadmap** is a calm graph in the style of spec 004: patterns as rounded boxes with a progress ring, the next recommended ones with a soft glow.
- **Difficulty** in words and a quiet colour: easy, medium, hard.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The first wave has at least 3 problems in each of the 18 patterns (54 or more), the full course about 150.
- **SC-002**: A submission with all cases ends within 5 seconds in 9 of 10 cases, in every language.
- **SC-003**: For every problem and language the CI check of FR-004 passes.
- **SC-004**: None of the hostile programs in Go or Python escapes or exhausts the machine.
- **SC-005**: A person who knows LeetCode cannot find a statement or example taken from it in a sample of 20 problems.

## Decisions

Jean chose the recommended answer to all of them (2026-12-17).

| Question | Recommended | Instead |
|---|---|---|
| Languages at the start | Rust, C, Go, Python; C++ in the second step if the image grows by less than 300 MB | all five at once; or Rust and C only |
| Hidden cases | input shown only for small, failed cases marked showable | always shown after a failure: easier, but invites coding against the tests |
| One solution or one per language for progress | counts once, any language; each language keeps its own solved mark | each language counts separately on the belt |
| Who writes the problems | Claude writes them in waves of 18 (one per pattern), Jean looks at a sample | Jean writes or reviews every one |

## Assumptions

- **Copyright:** ideas, algorithms and the names of patterns are not protected; concrete texts, examples and test data are. Writing everything ourselves is the safe way. Not legal advice; if KataLab ever earns money, a short legal check is worth it.
- Python runs without third-party packages; Go with its standard library only.
- The sandbox image grows by Go (about 250 MB) and Python (about 50 MB); the plan measures it.
- Go and Python as runner languages also open later courses of their own kind (like Rustlings for Go), see Later.

### Order of building

1. Story 3 (Go and Python in the runner, with hostile tests), then story 1 with the harnesses and the first 18 problems.
2. Stories 2 and 4, then the rest of the first wave.
3. Story 6 (C++), story 5, then further waves up to about 150.

### Later, not here

- Courses for Go and Python in the style of Rustlings (existing open collections with a fitting licence, or our own).
- Java, TypeScript.
- Measuring memory as a verdict, contests, rankings.
- Problems written by the tutor for a weak concept.

# Feature Specification: Isolated Runner

**Feature Branch**: `001-isolated-runner`

**Created**: 2026-12-13

**Status**: Built (2026-12-13); not deployed

**Input**: User description: "Server-based runners that check Rustlings and Clings exercises. The runner is a separate service, at first on the same system as everything else, so that it can be scaled later. The submitted code itself must be isolated. Keep it simple at the start."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Check a solution (Priority: P1)

A learner sends their version of an exercise and learns whether it is solved.
If not, they see what the compiler or the tests say, as they would in a
terminal.

**Why this priority**: This is the product. Without it there is nothing to learn with.

**Independent Test**: Send the unsolved and the solved version of one Rust and one C exercise and compare the verdicts.

**Acceptance Scenarios**:

1. **Given** a Rust exercise with tests, **When** the learner sends a correct solution, **Then** the verdict is "solved" and the test output is shown.
2. **Given** the same exercise, **When** the code does not compile, **Then** the verdict is "does not compile" with the complete compiler message, including line numbers that match the learner's file.
3. **Given** the same exercise, **When** the code compiles but a test fails, **Then** the verdict is "tests failed" and names the failed test.
4. **Given** a Rust exercise that also demands clean lints, **When** the code works but a lint complains, **Then** the verdict is "lint failed" with the message.
5. **Given** a C exercise, **When** the learner sends a correct or a broken solution, **Then** verdict and output follow the same rules as for Rust.
6. **Given** a visitor who is not signed in, **When** they send code, **Then** it is refused and nothing is run.

---

### User Story 2 - Hostile code does no harm (Priority: P1)

Somebody sends code that tries to read foreign files, reach the network,
exhaust the machine or stay alive after its run. Nothing happens outside its
own sandbox, and other learners do not notice.

**Why this priority**: The runner shares a machine with other services. Without this story the first one must not go online.

**Independent Test**: A fixed collection of hostile programs runs against a real runner; each must end with the expected verdict and leave no trace.

**Acceptance Scenarios**:

1. **Given** code that loops forever, **When** the time limit is reached, **Then** the run is stopped and the verdict says "time limit" and names the limit.
2. **Given** code that allocates memory without end, **When** the limit is reached, **Then** only this run ends and the verdict names the limit. **Given** code that starts processes or fills the disk without end, **Then** only this run is affected; the program gets the error of its system ("no space left") and the verdict is "program failed".
3. **Given** code that prints without end, **When** the output limit is reached, **Then** the output is cut, marked as cut, and the run is stopped.
4. **Given** code that opens a connection to the internet, the local network or a service on the same machine, **When** it runs, **Then** every attempt fails.
5. **Given** code that looks for files, environment values or processes of the host, the backend or another run, **When** it runs, **Then** it finds none.
6. **Given** code that attacks while it is being compiled (for example by including files of the host in the program), **When** it is compiled, **Then** the same limits and the same isolation apply.
7. **Given** a run that left files and background processes, **When** the next run starts, **Then** nothing of it is there.
8. **Given** that the isolation is not working on the machine, **When** a learner sends code, **Then** the run is refused with "not available at the moment" and is not executed with weaker protection.

---

### User Story 3 - Fair under load (Priority: P2)

Many learners press "run" at once. Each gets an answer or a clear message,
and nobody can occupy all places.

**Why this priority**: The machine is small and the service is free. One learner alone works without it.

**Independent Test**: Send more runs at once than there are places, from several accounts, and look at order and answers.

**Acceptance Scenarios**:

1. **Given** that all places are taken, **When** a learner sends code, **Then** the run waits and the learner sees that it is waiting.
2. **Given** a learner whose run is still waiting or running, **When** they send a newer version, **Then** the older run is cancelled and only the newer one counts.
3. **Given** that the waiting line is full, **When** another run arrives, **Then** it is refused at once with "too busy, try again in a moment".
4. **Given** a learner who sends far more runs than a person would, **When** they pass the limit per minute, **Then** further runs are refused and the limit is named.

---

### User Story 4 - A second runner (Priority: P3)

The operator adds another runner, on the same or another machine, and the
load spreads, without a change to the backend's code.

**Why this priority**: It is why the runner is a service of its own, but one runner is enough at the start.

**Independent Test**: Start a second runner, add it to the configuration, send runs; stop one runner and see that the other answers.

**Acceptance Scenarios**:

1. **Given** two configured runners, **When** many runs arrive, **Then** both work.
2. **Given** two runners of which one is down, **When** a run arrives, **Then** the other takes it.
3. **Given** a caller who is not the backend, **When** they call a runner directly, **Then** they are refused.

### Edge Cases

- The source is empty, larger than the limit or not valid text: refused before a sandbox starts, with the reason.
- The exercise id does not exist: "not found", nothing runs.
- The runner stops in the middle of a run: the learner sees "interrupted, please run again"; the run is not counted as a failed attempt.
- The learner closes the page during a run: the run is cancelled and its place becomes free.
- The output contains control characters, invalid text or markup: it is shown harmlessly as text.
- The learner's code prints something that looks like a "solved" message: the verdict does not come from the output, so it does not change.
- The code removes or changes the tests that are part of the exercise file: see FR-007.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST check a submitted source text against one known exercise and return one verdict: solved, does not compile, tests failed, lint failed, program failed, time limit, memory limit, output limit, cancelled or interrupted.
- **FR-002**: The result MUST contain the output of compiler, linter, program and tests, and the duration.
- **FR-003**: The system MUST support exercises in Rust and in C. Adding a language MUST NOT change what a learner's request or result looks like.
- **FR-004**: What "solved" means MUST match the original: for Rustlings compiling, running, passing tests and passing lints (a few lints always, every warning where the exercise demands it); for C compiling without warnings and running successfully under the checks for memory errors that the original uses.
- **FR-005**: Only signed-in accounts MUST be able to run code.
- **FR-006**: The learner MUST only be able to choose the exercise and the source text, never commands, compiler options, limits or file names.
- **FR-007**: Exercises whose tests are in the learner's own file MAY be passed by changing the tests. This is accepted, as in the original; the learner only cheats themselves.
- **FR-008**: Each run, including compiling, MUST happen in its own fresh sandbox that is removed afterwards.
- **FR-009**: A sandbox MUST have no network and no access to files, processes, environment or secrets outside itself.
- **FR-010**: Submitted code MUST NOT run directly on the operating system core it shares with other services; a separate isolation layer is required.
- **FR-011**: The system MUST enforce limits for time, memory, processor, processes, disk, output and source size. The operator can configure them, except the source size.
- **FR-012**: If the isolation is not available, the system MUST refuse runs.
- **FR-013**: The system MUST limit runs at the same time, waiting runs, and runs per account and minute, and MUST allow each account one active run.
- **FR-014**: The runner MUST be a service of its own that accepts calls only from the backend, holds no learner data after a run and knows no accounts.
- **FR-015**: The runner MUST be able to run on the same machine as the backend or on another, by configuration alone.
- **FR-016**: The operator MUST be able to see how many runs happened, with which verdict and duration, how many wait, and whether isolation works. Logs MUST NOT contain submitted source text.

### Key Entities

- **Exercise**: one task of a course: id, language, what counts as solved. In this feature a small fixed set; the full courses follow in spec 002.
- **Run**: one check of one source text for one account: exercise, state (waiting, running, finished), verdict, output, duration.
- **Limits**: the bounds of a run and of the whole runner, set by the operator.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: On an idle system, 95 % of the runs of a normal exercise show their result within 3 seconds.
- **SC-002**: 100 % of the hostile programs in the collection end with the expected verdict, and afterwards no process, file or sandbox of theirs is left.
- **SC-003**: While hostile programs run without pause, other services on the machine stay reachable and normal runs still finish within 10 seconds.
- **SC-004**: For every exercise in the set, the original solution is "solved" and the unsolved original is not, unless the original itself says otherwise.
- **SC-005**: With 20 learners sending at the same time, each gets a verdict or a clear refusal within 60 seconds.
- **SC-006**: A second runner is in use within 10 minutes, with configuration alone.

## Assumptions

- The first runner stands on the same machine as Jean's other services (`public`). With its 6 GB of memory (2026-12-13) that means two runs at a time; with 12 GB, which Jean can assign, eight. The number is a setting, and the waiting line carries the rest.
- Starting values of the limits: 10 s for compiling and 10 s for running, 512 MB memory, one processor core, 64 processes, 64 MB disk, 64 KB output, 64 KB source, 30 runs per account and minute. A first measurement on Jean's PC (one core, plain container, 2026-12-13) took 0.1 to 0.3 s to compile a Rustlings solution and stayed below 350 MB; the plan repeats it on the target machine with the isolation.
- The isolation technology is chosen in the plan. It must be replaceable without changing the backend.
- Accounts come from the template (created by an admin). Registration and Google sign-in follow in spec 003.
- The test set is about ten exercises: Rust with and without tests, one with lints, one with threads, and C. Sources are Rustlings (MIT) and a-hariti/clings (MIT according to its README).
- Results are not stored; progress belongs to spec 003.

### Later, not here

- Editor and course navigation (spec 002), progress and registration (spec 003).
- Programs that read input while running, projects with several files, additional libraries.
- Automatic scaling, runners in several regions.

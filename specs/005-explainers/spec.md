# Feature Specification: Explainers

**Feature Branch**: `005-explainers`

**Created**: 2026-12-13

**Status**: User stories 1 to 14 deployed (2026-12-14); SC-001 open

**Input**: User description: "Interactive pages that explain complex topics, for example Rust lifetimes, C topics such as compiler optimizations, data types. Take up the questions in my own learnings, like the comparison of data types across platforms and languages."

Sources: Jean's notes in `E:\training\c\leanings` and the drafts in round 1 of
[KataLab Design-Konzepte](https://claude.ai/artifact/TAxunjKnqKjFsLzsjd7D2m#page-runde1).
They show how the three pages work; the look comes from spec 004.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Understand by trying (Priority: P1)

Somebody opens an explainer, changes one thing, and sees at once what follows
from it. Each page answers one question and shows the mechanism at work
instead of describing it.

**Why this priority**: That is the feature. One good page is already worth it.

**Independent Test**: Give a page to somebody who does not know the answer, and ask them the question afterwards.

**Acceptance Scenarios**:

1. **Given** an explainer, **When** it opens, **Then** it shows a question, a working example in an interesting state, and the controls next to it, without scrolling on a laptop.
2. **Given** a control, **When** it is used, **Then** picture, code and explanation change together, at once and without a connection to the server.
3. **Given** an interesting state, **When** the address is copied and opened elsewhere, **Then** the same state is shown.
4. **Given** a page, **When** somebody reads to its end, **Then** they find the rule to remember in one or two sentences.

---

### User Story 2 - How big is a long? (Priority: P1)

Data types on different machines and in different languages.

**Why this priority**: Jean's own example, and the first trap when C code moves between Windows and Linux.

**Independent Test**: Find out with the page why a program prints a negative number on Windows only.

**Acceptance Scenarios**:

1. **Given** the page, **When** the learner switches between 64-bit Linux and macOS, 64-bit Windows, 32-bit Linux and an 8-bit microcontroller, **Then** the bytes of each type are drawn, and those that change are marked.
2. **Given** a machine, **When** it is chosen, **Then** the learner sees what a small program prints that stores 3 000 000 000 in a `long`, and why.
3. **Given** the page, **When** the learner looks for another language, **Then** they see the types of the same width in Rust, Go and Java, and which of them depend on the machine.
4. **Given** the page, **When** the learner switches between x86 and Arm Linux, **Then** they see that a plain `char` has a sign on one and none on the other, and what the byte 0xE4 becomes.
5. **Given** the page, **When** the learner wants to know why there are two models, **Then** a short passage tells the reason: Unix code kept pointers in `long`, Windows code relied on 32 bits.

---

### User Story 3 - What the optimizer does to your code (Priority: P1)

**Why this priority**: It explains why wrong C code often works until it is released.

**Independent Test**: Explain with the page why a loop that waits for a flag disappears.

**Acceptance Scenarios**:

1. **Given** three small C functions (waiting for a flag, checking an overflow, a sum), **When** the learner switches between no, some and full optimization, **Then** they see the machine code of each level, the number of instructions, and one explanation of what happened.
2. **Given** a function with undefined behaviour, **When** the learner chooses the corrected version (`_Atomic`, `volatile`, `unsigned`), **Then** they see that the code comes back, and when which correction is right.
3. **Given** the waiting loop, **When** `volatile` is explained, **Then** the page says that it is not enough between threads.

---

### User Story 4 - A borrow must not outlive its owner (Priority: P1)

Rust lifetimes as ribbons beside the code.

**Why this priority**: Lifetimes are where many give up Rustlings.

**Independent Test**: Solve the lesson on lifetimes after the page.

**Acceptance Scenarios**:

1. **Given** a program with two owners and a borrow, **When** the learner picks one of at least three variants, **Then** a ribbon for each value runs from the line where it begins to the line where it ends, and an overlap that is not allowed is marked.
2. **Given** a variant that does not compile, **When** it is shown, **Then** the message of the compiler is shown with the place it means.
3. **Given** a variant without the lifetime in the signature of the function, **When** it is shown, **Then** the page explains what the compiler cannot know and what `'a` tells it, and that `'a` does not make anything live longer.

---

### User Story 5 - The right page at the right moment (Priority: P2)

Explainers and exercises lead to each other.

**Why this priority**: The pages are most useful to somebody who is stuck, but they work alone.

**Independent Test**: Open a lesson on lifetimes, go to the page and back to the same exercise.

**Acceptance Scenarios**:

1. **Given** an exercise of a lesson with an explainer, **When** the learner looks at the task, **Then** a link leads to the page; coming back, code and result are as before.
2. **Given** an explainer, **When** the learner has read it, **Then** it offers the lessons of both courses that practise it.
3. **Given** the start page or the navigation, **When** somebody looks for explainers, **Then** they find all of them with question and small picture, and the search finds them too.

---

### User Story 6 - Why is this struct so big? (Priority: P1, added 2026-12-14)

**Independent Test**: Say how big a struct of `char`, `double`, `char`, `int` is, and make it smaller.

**Acceptance Scenarios**:

1. **Given** a struct of four fields, **When** the learner changes the order of the fields, packs it or changes the machine, **Then** every byte is drawn with its field or as empty, and the page says why.
2. **Given** the same struct in Rust, **When** the learner reads on, **Then** they see that Rust orders the fields by itself, and how to stop it.

---

### User Story 7 - What do the bytes of a number mean? (Priority: P1, added 2026-12-14)

**Independent Test**: Explain with the page why a counter jumps from 127 to -128, and why 0.1 + 0.2 is not 0.3.

**Acceptance Scenarios**:

1. **Given** a byte, **When** the learner flips its bits or counts up and down, **Then** they see it as a number with and without a sign, and what happens at the ends.
2. **Given** a number of four bytes, **When** the learner changes the byte order, **Then** they see the bytes as they lie in memory.
3. **Given** 0.1 + 0.2, **When** the learner switches between `double` and `float`, **Then** they see the bits and the exact values behind them.
4. **Given** three small programs, **When** the learner reads what they print, **Then** the page explains promotion, mixing signed and unsigned, and `EOF` in a `char`.

---

### User Story 8 - Who cleans up this memory? (Priority: P1, added 2026-12-14)

**Independent Test**: Say after the page why a forgotten `free` is noticed late, and why Rust needs none.

**Acceptance Scenarios**:

1. **Given** a small program in C or Rust, **When** the learner goes forward and back step by step, **Then** they see the line, the stack with its functions and variables, the heap, and which address leads where.
2. **Given** C, **When** the learner chooses a mistake (`free` forgotten, used after `free`, address of a local variable), **Then** they see how it comes about and what a tool says about it.
3. **Given** Rust, **When** a value is moved, **Then** they see that the owner changes and the memory stays, and why the old name cannot be used.

---

### User Story 9 - Which types does a language have? (Priority: P1, added 2026-12-14)

Asked for by Jean on 2026-12-14, with calls across languages, threading, static and dynamic linking and C for embedded systems.

**Independent Test**: Find the type of Rust that a `char` of Java fits into.

**Acceptance Scenarios**:

1. **Given** C, Rust, Go or Java, **When** the learner chooses it, **Then** they see every built-in type with size, range and one sentence, and its relatives in the other three.
2. **Given** all four, **When** the learner asks what they share, **Then** they see which types have the same bits, and where only the idea is the same.

---

### User Story 10 - How do two languages call each other? (Priority: P1, added 2026-12-14)

**Independent Test**: Say which parts of a Rust function must change so that C can call it, and why the call is not slower.

**Acceptance Scenarios**:

1. **Given** a function in C and in Rust, **When** the learner changes what it takes or the platform, **Then** they see in which register or place each argument travels, and the machine code of both.
2. **Given** the page, **When** the learner wants to pass text, lists, structs or memory, **Then** they find what goes as it is and what needs an agreement.
3. **Given** Rust and Go, **When** the learner asks for the cost, **Then** they see the call itself and why Go has to do more.

---

### User Story 11 - Why do two threads lose count? (Priority: P1, added 2026-12-14)

**Independent Test**: Find an order in which two threads that both add one end with 1, and say what prevents it.

**Acceptance Scenarios**:

1. **Given** two threads, **When** the learner decides which one does its next step, **Then** they see registers, memory and the order so far, and at the end whether a count is lost.
2. **Given** an atomic or a mutex, **When** the learner tries any order, **Then** the result is right, and a thread that has to wait says so.
3. **Given** the page, **When** the learner reads on, **Then** they find what threads share, what the processor does, why Rust refuses the program, and which means fits what.

---

### User Story 12 - Why does nobody move on? (Priority: P1, added 2026-12-14)

**Independent Test**: Explain with the page why a fixed order of locks prevents a deadlock, and what went wrong on Mars in 1997.

**Acceptance Scenarios**:

1. **Given** two threads and two locks, **When** the learner decides who goes next, **Then** they can get both stuck, see who has what, and fail to do so when both keep to one order.
2. **Given** three tasks with priorities, **When** the learner gives the middle one more to do, **Then** the most important one comes too late, and with priority inheritance it does not.
3. **Given** the story of Mars Pathfinder, **When** it is told, **Then** its sources are named.

---

### User Story 13 - How does a file become a program? (Priority: P1, added 2026-12-14)

**Independent Test**: Say who complains about a missing function, and what to do when a program does not find its library.

**Acceptance Scenarios**:

1. **Given** two files in C, **When** the learner goes from stage to stage, **Then** they see what each tool makes of them, and where the address of the called function comes from.
2. **Given** a library, **When** the learner links it statically or dynamically, **Then** they see size, what the program needs, and what speaks for and against it, also for Rust and Go.
3. **Given** a typical mistake, **When** the learner chooses it, **Then** they see the message and how to get rid of it.

---

### User Story 14 - What is different in C on a microcontroller? (Priority: P1, added 2026-12-14)

**Independent Test**: Name three things in a program for a PC that go wrong on an Arduino, and say what to do about each.

**Acceptance Scenarios**:

1. **Given** a counter of two bytes that an interrupt changes, **When** the learner lets the interrupt come at different moments, **Then** they see when a number comes out that never was, and how to prevent it.
2. **Given** a pin, **When** the learner leaves out `volatile`, **Then** they see which writes the compiler has removed.
3. **Given** a small int and little memory, **When** the learner tries the examples, **Then** they see the wrong result, the warning, and where the stack runs into the variables.
4. **Given** the page, **When** the learner reads on, **Then** they find what an interrupt may do and a list of what to look out for.

### Edge Cases

- A phone: code and picture stand below each other, controls stay in reach, nothing has to be dragged precisely.
- Keyboard and screen reader only: every state can be reached, and each picture has its content as text.
- The device asks for less motion: states change without a transition.
- An address with a state that does not exist any more: the page opens in its first state.
- A new version of a compiler gives other output: the check notices it before a visitor does.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST offer three explainers at first: data types, optimizer, lifetimes.
- **FR-002**: Explainers MUST be open to everybody, like the courses, and need no account.
- **FR-003**: Machine code, compiler messages, sizes and program output on a page MUST come from real tools. The page MUST name tool, version and target.
- **FR-004**: It MUST be possible to produce these outputs anew with one command, and a check MUST fail if a page shows something else.
- **FR-005**: What no tool at hand can produce MUST carry its source, for example the document of the platform.
- **FR-006**: Explainers MUST work without running code on the server; they cost no place in the line of runs.
- **FR-007**: The state of a page MUST be in its address.
- **FR-008**: A page MUST have one question, at most a handful of controls, and one rule to remember.
- **FR-009**: Lessons and explainers MUST be linked in both directions (User Story 5), without changing the files of the original exercises.
- **FR-010**: A further explainer MUST be possible without a change to the other pages or to the database.
- **FR-011**: Explainers MUST use the building blocks of spec 004 and work in both modes.

### Key Entities

- **Explainer**: name, question, summary, small picture, rule to remember, lessons it belongs to.
- **Example**: code in variants, each with the recorded output of a tool, its version and target.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Three people who could not answer the question of a page before can answer it after at most five minutes with it.
- **SC-002**: A change of a control shows its result within 100 ms.
- **SC-003**: Every output on the pages is the same as that of the named tool, checked automatically.
- **SC-004**: Everything works at a width of 360 pixels and by keyboard only.

## Assumptions

- The pages are in English, like everything in KataLab. Jean's notes are in German and are rewritten, not copied.
- The examples are prepared; learners choose between variants and do not type code.
- Spec 004 is built first.

### Later, not here

All topics agreed so far are built.

Also later: own code in an explainer, run by the runner; a mark for pages one has read.

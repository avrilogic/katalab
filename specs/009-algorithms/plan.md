# Implementation Plan: Algorithms and Data Structures

**Branch**: `009-algorithms` | **Date**: 2026-12-17 | **Spec**: [spec.md](spec.md)

This plan covers step 1 of the spec's order of building: story 3 (Go and
Python in the runner), then story 1 with the harnesses and the first 18
problems. "Too slow", the roadmap and the rest of the first wave (step 2) get
their part here when their turn comes.

## Go and Python in the runner (story 3)

Measured on 2026-12-17 in the sandbox image:

| | |
|---|---|
| Go 1.27, without tests and documents | 187 MB |
| its build cache of the whole standard library | 176 MB |
| Python 3.13 of Debian | about 50 MB |
| `go build` of a solution with a cold cache in 64 MB of `/tmp` | 4 s, 33 MB written |
| the same with the cache of the image, read-only | 0.2 s |

So the cache is made when the image is built, for every package of the
standard library, plus the facts `go vet` needs for the packages solutions
usually import, and the sandbox reads it without writing (`GOCACHE`,
`GOFLAGS=-trimpath` the same in both). A package outside that set fails in
`go vet` with "not in std"; that is a limit of a standard-library-only
sandbox and is named in `docu/runner.md`. No cgo, no network, no other
toolchain (`GOTOOLCHAIN=local`, `GOPROXY=off`).

Python runs isolated (`-I`, no environment, no user site) and without
bytecode files (`-B`); compiling the text first makes a syntax error "does not
compile".

The hostile programs of `backend/internal/check/rpc` gain Go and Python
versions: endless loop, memory, goroutines and threads, processes and fork
bomb, network, files of the host, root, disk, output, cgo, a program that
claims to be solved.

**Rolling out** needs a new runner image on its own machine
(`deploy/runner/update.sh`, docu/deployment.md); until then Go and Python
problems are not offered on the public instance.

## Problems (story 1)

```mermaid
flowchart LR
    F[backend/problems/&lt;id&gt;/<br/>problem.json, tests.json,<br/>starter.*, solution.*,<br/>explanation.md] --> CAT[catalogue]
    CAT --> RUN[run: learner's code +<br/>harness of the language +<br/>the inputs]
    RUN -- one sandbox --> R[runner]
    R -- one line per case,<br/>behind a marker --> RUN
    RUN -- compares with the expected<br/>outputs, which never leave the backend --> V[verdict]
```

**A problem is a folder** (FR-002): `problem.json` (title, statement,
examples, limits, difficulty, pattern, concepts, the classic pattern, the
function's signature in a small type language: `int`, `bool`, `string`,
`int[]`, `string[]`, `int[][]`), `tests.json` (cases: arguments, expected
result, showable), `starter.<ext>` and `solution.<ext>` for Rust, C, Go and
Python, `explanation.md`. A course of the kind "problems" (`algorithms`) lists
them by pattern; a test of the package proves for each problem and language
that the reference solution passes and the starter does not (FR-004, in CI
when a runner is there, like the other runner tests).

**The harness** (FR-006) is written by the backend from the signature: a
`main` in the learner's language that holds the inputs as literals, calls the
learner's function for each case, and prints its result as one line of JSON
behind a marker that is new for every run. Expected results stay in the
backend; the runner sees inputs only. Printing for debugging stays possible:
lines without the marker are the learner's.

**Run and Submit** (FR-007, FR-008): "Run" sends the examples and shows input,
expected and actual output for each; "Submit" sends every case and shows how
many passed, the first wrong one with its number, and its input only if it is
showable. What the learner printed is shown for "Run" only, so that hidden
inputs cannot be printed out.

**Solved per language** (FR-012): every language of a problem is an exercise
of its own for works and runs (`algorithms/<problem>/<language>`); the course
counts a problem as solved when one of them is.

## Step 2: the roadmap, the rest of the first wave, too slow (stories 4 and 2)

**The first wave** has three problems per pattern, 54 in all (SC-001), written
like the first 18 and proven the same way: every reference passes in every
language, every starter fails.

**The roadmap** is the course page of a problems course: the patterns in rows
by the length of their chain of prerequisites (`requires` in `course.json`),
each a rounded box with a ring of its progress. A pattern whose prerequisites
are finished is "next" and glows softly; nothing is locked. Choosing a pattern
shows its introduction and its problems, easy first, below the map
(`?pattern=<id>`). The course has its own belt, and a problem counts once.

**Too slow** follows as its own part: large cases made by a generator with a
fixed seed inside the harness, so that megabytes of input never travel, and a
time limit per case and language measured from the reference.

## Step 3: C++, explainers, further waves (stories 6 and 5)

**C++** (story 6). Measured 2026-12-17: `g++` 14 of the same Debian suite as
`gcc` adds about 60 MB to the sandbox image, well under the 300 MB of the
decision, so it comes in: C++23, warnings as errors, the sanitizers, like C.
The harness passes `std::vector`, `std::string`, `long long` and the node
types of the starter by value. A problem offers the languages it has files
for; Rust, C, Go and Python are required, C++ comes wave by wave, starting
with the 18 problems of the first wave. Limits per language as before; with the
sanitizers C++ measured 4 to 306 ms on the large cases.

**Explainers** (story 5). One page per central pattern in `/explained`:
two pointers, sliding window, binary search, heap, graph search (breadth and
depth first on one maze) and a table of dynamic programming. The algorithm
runs in the browser on the learner's input and records its steps, so a
changed input changes the steps at once and needs no run (scenario 1). The
examples are not problems of the course (the pair closest to a target, the
longest stretch within a budget, the first place at least a value, a maze,
the ways to pay with coins), so that a page never shows the solution of a
problem it leads to. The pattern's box below the roadmap and each of its
problems link to them; the tutor knows them from `pages.json` (scenario 2).

**Further waves** (T021). 96 problems more, 150 in all, five to six more per
pattern; with them C++ for the 36 problems of the first wave that lacked it,
so that C++ is now required like the other four. The generator makes `int[]`
and texts only, so problems whose large case would need a grid or a list of
words take flat lists (`xs`, `ys`) or have a larger case written out; where
the result of a large case would be a long list, the problem returns a sum
or a position instead. The harness of C learned results of type `string[]`
and `int[][]`, the C++ harness the smallest `long long`, and the Rust harness
puts its marker into the format string, as clippy's warnings about it filled
the output.

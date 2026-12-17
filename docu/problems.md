# Problems

The algorithms course of [spec 009](../specs/009-algorithms/spec.md): problems
solved by writing one function, in Rust, C, Go or Python, and for more and
more of them in C++.

## A problem is a folder

`backend/problems/<id>/`, listed by pattern in `backend/problems/course.json`
(with `patterns/<pattern>.md` as the introduction of each pattern):

| File | Holds |
|---|---|
| `problem.json` | title, difficulty, the classic pattern, concepts, the function's name (snake_case; Go uses camelCase), parameters and result, limits |
| `statement.md`, `explanation.md` | the story and the task; the idea and its cost, shown with the solution |
| `tests.json` | cases: arguments and expected result as JSON; `example` cases are shown and run by "Run examples", `showable` ones may show their input after they failed |
| `starter.*`, `solution.*` | for each language (C++ only where it is written yet; the others are required); the Go files begin with `//go:build ignore`, which the loader removes, so that the go command does not take them for a package |

Types: `int` (64 bits), `bool`, `string`, `int[]`, `string[]`, `int[][]`
(rectangular), `list` and `tree` (as level order with `null`). In C an array
comes with its length (`name_len`), a grid as `name_rows`, `name_cols` and a
variable-length array, a list result is the head, an `int[]` result is
`malloc`ed with its length in `*out_len`, a `string[]` result is a `malloc`ed
array of `malloc`ed strings with its length in `*out_len`, and an `int[][]`
result is one `malloc`ed array, row by row, with `*out_rows` and `*out_cols`. Lists and trees bring their node
type in the starter.

**Every text, example and test is written for KataLab** (FR-005): the classic
pattern is named, its usual wording and data are not used.

## Checking

The backend writes a harness from the signature (`backend/internal/run/harness`, an adapter of `run`):
the learner's function, the inputs as literals of the language, and one line
per case behind a marker that is new for every run. Expected results never go
to the runner; `judge.go` compares them in the backend, numbers by value and
lists in any order where the problem says so. A submission hides what the
program printed, so hidden inputs cannot be printed out.

A problem in one language is an exercise of its own for works and runs
(`algorithms/<problem>/<language>`); the course counts it once, solved in
any language. Languages are offered as far as a runner that is ready names
them, so Go and Python appear by themselves once the runners have them.

## Too slow

A large case in `tests.json` has `generate` instead of `args`: one entry per
parameter, either `{"value": …}` or `{"ints": n, "min": …, "max": …, "seed": …}`
or `{"text": n, "alphabet": …, "seed": …}`, plus its `size` ("n = 100,000").
The harness makes the input in the program with splitmix64, the same in all
four languages and in the authoring script that computed `expected`, so no
megabytes travel. Each call is timed by the harness, without the making of
the input.

`problem.json` names the `complexity` it expects and `limits_ms` per language:
ten times what the reference took on the runner, at least 250 ms (FR-010,
measured 2026-12-17). Slower than that on a large case, or not done when the
run's time runs out, is "too slow", with the case, its size and the expected
complexity. `naive.*` are right but slow solutions; the runner test proves they
are too slow in every language (FR-004). Large results are kept small (a
number), as the output of a run is limited to 64 KiB.

## Tests

- `backend/problems`: every problem is complete and fits its signature.
- `backend/internal/run`, with a runner: every harness with every type, and for
  every problem and language that the reference passes and the starter does not
  (FR-004).
- `webui/tests/api/problems.test.ts`, `webui/tests/browser/problems.test.ts`.

The first 18 problems were made with a script that also computed the expected
results from the Python solution; the files are the source now.

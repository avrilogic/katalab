# Data Model: Isolated Runner

Nothing is stored in PostgreSQL. Runs live in memory until their result is
delivered.

## Run (backend, module `run`)

The aggregate is the waiting line (`line.go`), because every rule below is
about the order of runs and not about a single one. A run is a ticket in it.

| Field | Meaning |
|---|---|
| id | UUIDv7 |
| account | who asked; from the session |
| exercise | id from the catalogue |
| source | UTF-8, 1 byte to 64 KiB, no NUL |
| state | see below |
| verdict, steps, duration | only when finished |

```mermaid
stateDiagram-v2
    [*] --> waiting: submit
    waiting --> running: a place is free
    waiting --> cancelled: newer run, page closed
    running --> finished: verdict from the runner
    running --> cancelled: newer run, page closed
    running --> interrupted: runner lost
    finished --> [*]
    cancelled --> [*]
    interrupted --> [*]
```

Rules:
- An account has at most one run in `waiting` or `running`; a new one cancels
  the old one.
- At most 100 runs wait. Above that: refused, "too busy".
- At most 30 runs per account and minute. Above that: refused, limit named.
- First come, first served. With one run per account nobody can fill the line.

## Verdict

`solved`, `does_not_compile`, `tests_failed`, `lint_failed`,
`program_failed`, `time_limit`, `memory_limit`, `output_limit`.
`cancelled` and `interrupted` are states, not verdicts; they never count as
an attempt.

## Exercise (catalogue, read only)

| Field | Example |
|---|---|
| id | `rustlings/variables1`, `clings/variables/declaration` |
| language | `rust`, `c` |
| has_tests | runs the tests too |
| strict_lints | every warning counts |
| source, solution | files; the solution is for our tests and never leaves the backend |

About ten exercises, embedded into the backend from `backend/exercises/`,
with the licence texts of their origin.

## Check (runner, module `check`)

What the runner receives: language, source, `has_tests`, `strict_lints`. It
knows no account and no exercise. It answers with the verdict and the steps
(name, exit code, duration, output, cut or not).

## Limits

| Setting | Start value |
|---|---|
| runs at the same time, per runner | 8; 2 while `public` has 6 GB |
| memory per sandbox | 512 MB, no swap |
| processors per sandbox | 1 |
| processes | 128 |
| `/tmp`, the only place to write | 64 MB |
| time for build, tests and lints together | 10 s |
| time for running | 10 s |
| output of all steps | 64 KiB |
| memory of the whole sandbox host | runs × 512 MB + 1 GB |

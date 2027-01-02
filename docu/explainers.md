# Explainers

Pages that answer one question each by letting people try it (spec 005):
`/explained`. They need no server and no account.

The tutor points at the explainers as well: a new one needs an entry in
`backend/crates/core/src/tutor/pages.json` ([tutor.md](tutor.md)).

## Where the outputs come from

Nobody types machine code or a message of a compiler into a page. The examples
are files in `webui/src/lib/explain/examples/`. `scripts/explainers.mjs` runs
them through clang and rustc in a container (`docker/explainers`) and writes
what these say into `recorded.json`:

```sh
node scripts/explainers.mjs           # writes the record
node scripts/explainers.mjs --check   # fails if the tools say something else
```

Both need Docker, so CI does not run them. Run `--check` after a change of an
example and after an update of Rust in `docker/sandbox-host/Dockerfile`, which
`docker/explainers/Dockerfile` follows. Sizes on other machines come from
clang's macros, values from its intermediate code; so nothing runs on Windows
or an Arduino.

What the texts claim is in `content.ts`, `memory.ts`, `ownership.ts`,
`types.ts`, `ffi.ts`, `threads.ts`,
`deadlock.ts`, `linking.ts`, `embedded.ts` and their tests hold it
against the record: that the loop is gone at O2, that a ribbon ends at the brace of its
block, that the marked line is the one the compiler names. If a new compiler
answers differently, the test fails and the text needs a look.

What no tool says (history, promises of a language) has its source on the page.

## The patterns of the algorithms course

Six explainers show a pattern of spec 009 step by step on an input the
learner types: two pointers, sliding window, binary search, heap, breadth
and depth first search in a maze, and a table of dynamic programming. No tool
records anything for them: `algorithms.ts` runs each algorithm in the
browser and keeps every step (the line of the Python program beside it, what
it looks at, one sentence), and `algorithms.test.ts` checks the results
against trying everything. `Steps.svelte` walks through the steps,
`ValuesField.svelte` takes the input; both keep their state in the address.
Their `lessons` are patterns (`['algorithms', '<pattern>']`); the pattern on
the course page and every problem of it link to them.

## The machine of the assembly course

Six explainers of spec 011 step through small programs in assembly:
registers, flags, addressing, the stack frame, the calling convention and a
system call. `machine.ts` is a tiny model of an x86-64 processor in the
browser: it reads the program as it stands on the page, knows only the
instructions these programs use, and keeps every state. Addresses of code
are the numbers of lines, which the pages say. `asm-explainers.ts` holds the
programs and their choices, `asm-explainers.test.ts` what the texts claim
(which bytes a write changes, which jump goes, where the frame lies), and
`MachineView.svelte` draws registers, flags, stack, memory and output beside
the code. The exercises themselves run on the real processor in the runner,
with the stepper of `webui/src/lib/asm`.

## The reference of registers and instructions

`/explained/platforms` sets x86-64, ARM64 and RISC-V side by side.
`platforms.ts` says what each register is for. What a compiler can confirm, the
script asks clang: where the arguments 1 to 8 go, which registers a function
saves before it uses them (Windows on x86-64 too), and three small functions
compiled for each. The instructions of the table are
`examples/arch_ops.<platform>.s`; the assembler has read every one, and their
sizes are recorded. `platforms.test.ts` holds the lists against that.

## Filters of the overview

`/explained` filters by language, level and topic; the filters combine and stay
in the address (`?language=asm&level=beginner&tag=registers`, or `area=memory`).
`filter.ts` holds the rules. Topics are the concepts of
`backend/exercises/explainers.json` and their areas ([practice.md](practice.md)).
Language and level stand in `explainers.ts`:

| Level | The page |
|---|---|
| beginner | needs no more than the first lessons of a course |
| intermediate | expects functions, pointers or ownership, or the first patterns |
| advanced | puts several of these together, or goes below the language |

The languages are those the page shows or explains; Assembly wherever it shows
machine code. C++ stands beside C where all that the page says about C holds
there too.

## Formulas

`<Formula tex="n \log n" />` on a page; see [formulas.md](formulas.md).

## Adding one

1. An entry in `explainers.ts`: question, summary, the rule to remember, level, languages, tools,
   the lessons that practise it. Start page, overview, search and the exercise
   pages of these lessons follow from it.
2. A page `webui/src/routes/explained/<id>/+page.svelte` inside of
   `<Explainer id="…">`.
3. A picture in `Art.svelte`.
4. Examples in the script, claims in the test.

Controls are `Choice` (radio buttons) and at most a handful of them. `chosen`
and `choose` of `state.svelte.ts` keep the state in the address, so every state
can be shared as a link. Read the address through them (or `asked`), never from
`page.url`: that follows a choice only after some frames, and the page would show
the choice before in between. All parts of a page share this one state; the
`useSearchParams` of runed keeps a copy per call, and two parts of a page that
write quickly would undo each other.

The topics agreed for later are in the [spec](../specs/005-explainers/spec.md).

An example must not be the solution of an exercise that its page leads to: the
lifetimes use `earlier`, not the `longest` of Rustlings.

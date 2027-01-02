# katalab Constitution

## Core Principles

### I. Keep it simple

One binary, one PostgreSQL database, one static SvelteKit app served by that
binary, and one runner: the only second service, because it executes code of
strangers (principle VII). No message broker, no cache server, no further
service, no ORM. A dependency comes in only when it saves clearly more than it costs, and the
plan names why. When two designs both work, the one with less code wins, even
if it is less general. What is "nice for later" goes to a *Later* list in the
spec, not into the code.

### II. A core that knows no technology

The backend is cut by business module (`course`, `run`, `tutor`, `account`), not by layer.
Each module has a core: its rules, its use cases and its ports. SQL, HTTP and
protobuf are adapters around it. `docu/architecture.md` shows the parts.

1. **A change of state is decided by a method of the aggregate.** SQL stores
   the result and nothing more: no `UPDATE … WHERE state = …` that
   replaces a rule, no rule in a handler.
2. **The core is a crate that depends on nothing that does input or
   output**, and a module of it uses the kernel and no other module. The
   architecture test checks it. If it fails, the code is in the wrong place.
   Widening its lists is an amendment of this document, never a fix on the
   way.
3. **A port exists only for what leaves the process or is not predictable**:
   database, network, clock, ids, randomness. It belongs to the module that
   uses it and is named after what that module needs, not after a table or a
   product.
4. **One port method is one transaction**, and no network call happens while
   one is open. What must survive a crash in between gets a state of its own.
5. **Every store method over owned data takes the actor and filters by it.**
   What belongs to somebody else is "not found". Each store has a test for
   this.
6. **Protobuf types stay in `rpc`**, and one function turns errors into
   Connect codes.
7. **The core reads no clock and makes no ids.** They come in as values, so
   every rule can be tested with fixed ones.
8. **A module without a rule of its own gets no aggregate.** Use case and
   store are enough (`account`). A list that decides nothing reads flat rows,
   but still through the port and with the actor.

Deliberately absent: event buses, CQRS, unit-of-work objects, a repository
per table, DTOs per layer, dependency-injection containers.

Things are saved with the version they were read with. If somebody was
faster, the call fails with `aborted` and changes nothing.

### III. The contract lives in `proto/`

The Connect services under `proto/katalab/v1/` are the only interface of the
backend. Code for the web app and the descriptor from which the backend's
build makes its own are generated (`npm run gen`), checked in and never edited
by hand. A change starts in the proto and stays backward compatible within
`v1`. Plain HTTP exists for the probes, the web app and the redirects of a
sign-in with another provider.

### IV. Nothing is trusted

- Every call needs a session except those on the list of public calls; a new
  service is closed until somebody opens it.
- The backend checks everything again; the web app only decides what to show.
- Outgoing calls go to addresses the operator allowed, follow no redirects and
  have a time limit.
- Password managers stay out of every field: the components in
  `webui/src/lib/components/ui` set the attributes of `webui/src/lib/no-fill.ts`,
  raw fields spread `noFill()`, and a test looks for those that do not. The
  only exceptions are sign-in fields (`autocomplete="username"` or
  `"current-password"`).
- Secrets come from the environment, never from the repo, and no log, answer
  or error text shows them. One exception: keys of the tutor's providers are
  entered by an admin and stored sealed with a secret from the environment.
- What a language model says is the text of a stranger. It is shown as text and
  starts nothing.

### V. Tested against the real thing

- Rules: plain tests of the aggregate, every action in every state.
- Stores and adapters: against a real PostgreSQL and a real HTTP server on
  localhost. No mocks.
- User stories: through the contract, as a browser would, in
  `webui/tests/api`. Every acceptance scenario has one.

### VI. Current dependencies

Before a dependency is added, its newest major version is looked up, not
remembered (`npm view <pkg> dist-tags`, `node scripts/deps.mjs outdated`).
Where the newest does not fit, `docu/versions.md` says why, with evidence.
SvelteKit is 3 or newer, never 2. A known vulnerability is fixed before other
work (`docu/updates.md`).

### VII. Submitted code is hostile

- Only the runner executes submitted code, never the backend. The runner has
  no access to the database, to sessions or to secrets of the backend.
- Every run gets a fresh sandbox that is thrown away afterwards: no network,
  no files but its own, hard limits for time, memory, processes and output.
  A plain container on the host's kernel is not enough.
- If the sandbox is not available, runs fail. There is no fallback to weaker
  isolation.
- The runner keeps no state between runs, so more of them can be added and
  moved to other machines without changing the backend.
- Escape attempts are part of the test suite, not a manual check.

## Technical Guardrails

- Rust (edition 2024), axum, `connectrpc` with `buffa`, PostgreSQL 19 through
  `sqlx`, plain SQL files as migrations. SQL is written in the `pg` adapter of
  each module, with bind parameters, and nowhere else. Workspace in `backend/`.
- SvelteKit 3 as a static SPA (`adapter-static`, `ssr = false`), Svelte 5
  runes, Tailwind CSS 4, shadcn-svelte, Connect-Web. App in `webui/`.
- Times are stored as `timestamptz` and shown in the browser's zone.
- UI text, identifiers, comments, commit messages and documentation in
  English. Mermaid where a diagram makes something clearer.
- An error says what is wrong and what to do; a refused limit names the limit.

## Development Workflow

- Features are specified with Spec Kit under `specs/NNN-name/`
  (`spec.md` → `plan.md` → `tasks.md`). An open `[NEEDS CLARIFICATION]` blocks
  the next document.
- A task is done when the checks in `CLAUDE.md` pass.
- A change of the database is a new numbered file; an applied one is never
  edited.
- Commit and push only when Jean asks.

## Governance

This constitution takes precedence over plans and tasks. A plan that deviates
says why under *Complexity Tracking*. Amendments change the version (MAJOR: a
principle removed or redefined; MINOR: one added; PATCH: wording) and the
date below.

**Version**: 1.3.1 | **Ratified**: 2026-12-13 | **Last Amended**: 2027-01-01

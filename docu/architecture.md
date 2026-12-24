# Architecture

One binary serves the API, the probes and the web app and talks to one
PostgreSQL database. The rules behind this page are principle II of the
constitution (`.specify/memory/constitution.md`).

```mermaid
flowchart LR
    B[Browser<br/>webui/]
    subgraph service[katalab, one process]
        RPC[rpc<br/>protobuf ↔ core]
        subgraph core[Cores: no SQL, no HTTP, no protobuf]
            CO[course<br/>exercises, work, progress]
            RU[run<br/>waiting line, limits]
            TU[tutor<br/>questions, budget]
            AC[account<br/>sessions]
            LI[live<br/>pages of an account]
            PR[practice<br/>concept map]
            RE[report<br/>bugs, ideas, answers]
        end
        PG[pg<br/>SQL]
        CAT[catalogue<br/>exercises in the binary]
    end
    DB[(PostgreSQL)]
    R[katalab-runner<br/>sandboxes]

    B -- Connect, session cookie --> RPC --> core
    PG -. implements ports .-> core
    CAT -. implements ports .-> core
    RU -- "ran", wired in server --> CO
    RU -- "ran", wired in server --> PR
    CO -- "changed", wired in server --> LI
    PG --> DB
    RPC -- Check --> R
    TU -- question --> M[language models]
    RE -- report --> PO[postgate]
```

Arrows of use point inwards: adapters know the core, the core knows nobody,
and no module knows another one. The wiring is in one place and is the only
code that knows everything. Code of strangers runs in the second service and
never in this one: [runner.md](runner.md).

## Where things are (Go)

| Package in `backend/` | Does |
|---|---|
| `cmd/katalab` | `serve`, `migrate`, `create-admin`, `healthcheck` |
| `internal/server` | the wiring: adapters into services, services into the mux, security headers, cross-origin check |
| `internal/kernel` | errors with a kind, the actor, clock and ids |
| `internal/course` | core of learning: `course.go` (aggregate `Work`: saving against a version, solved once), `service.go` (use cases). `pg`, `rpc`, `catalogue` are its adapters. In `pg`, `query.sql` holds the SQL, sqlc writes `query.sql.go` and `sqlc_*.go` from it |
| `internal/run` | core of checking solutions: `line.go` (aggregate: who runs, who waits, fairness), `run.go` (use case, ports `Runner` and `Catalogue`). Keeps nothing in the database |
| `internal/run/rpc`, `catalogue` | its adapters; `rpc` also holds the client that calls the runners |
| `internal/check` | core of the runner: commands, verdict, limits. `docker` makes the sandboxes, `rpc` serves the backend |
| `cmd/katalab-runner` | the runner service |
| `exercises` | the exercises with their solutions |
| `problems`, `design` | the algorithms course ([problems.md](problems.md)) and the system design course ([system-design.md](system-design.md)) |
| `asm` | the assembly course ([assembly.md](assembly.md)) |
| `internal/account` | core of signing in: passwords, sessions, throttle. No aggregate, because an account has no states |
| `internal/account/pg`, `rpc`, `google`, `idp`, `mail` | its adapters; `rpc` also holds the interceptor that demands a session. `idp` is a client for any OpenID provider |
| `internal/tutor` | core of the tutor: `tutor.go` (what is set up), `money.go` (limits, cost), `prompt.go`, `service.go`, `admin.go`. `provider` asks the models ([tutor.md](tutor.md)) |
| `internal/live` | core of keeping devices in step: `live.go` (the hub: watchers per account, limits). `rpc` streams it with a heartbeat ([spec](../specs/007-live-sync/plan.md)) |
| `internal/practice` | core of the concept map: `level.go` (the rule from actions to levels, pure), `service.go`. `pg`, `rpc`, `catalogue` are its adapters ([practice.md](practice.md)) |
| `internal/report` | core of reporting problems: `report.go` (rules, limits, delivering answers). `postgate` is the inbox, `pg` remembers how far the answers are read ([reports.md](reports.md)) |
| `internal/platform` | serves every module and knows none: `config`, `db` with the migrations, `password`, `rpcx` (error mapping), `webui`, `testdb` |
| `internal/arch_test.go` | the dependency rule as a test |
| `gen` | generated from `proto/` |

The aggregate keeps its fields closed (`type Work struct`).
`Data()` hands out a copy, `Restore` is for stores. So a state can only change
through a method.

The architecture test reads the source files itself instead of running
`go list`. `go test` caches results and knows only the files a test opens
itself; with `go list` it kept answering "ok" after a forbidden import had
been added.

## A work's life

What an account has for an exercise. The row appears with the first save or
the first success.

```mermaid
stateDiagram-v2
    [*] --> untouched
    untouched --> started: save
    started --> untouched: back to the original
    untouched --> solved: a run succeeds
    started --> solved: a run succeeds
    solved --> solved: save, start over
```

- **Solved comes from a run only.** `run` tells its port `Recorder` of every
  run, and the wiring leads a success to `course` and every run of a member to
  `practice`. The page cannot claim it.
- **The version belongs to the source.** Noting a success does not raise it, so
  it never disturbs somebody who is typing.

## Saving while typing

```mermaid
sequenceDiagram
    participant E as Editor
    participant L as localStorage
    participant S as Service
    E->>L: every change, at once
    Note over E: one second of silence, or another exercise, or the page is hidden
    E->>S: SaveWork(source, version 3)
    alt still version 3
        S-->>E: version 4
        E->>L: remove
    else another device was faster
        S-->>E: aborted
        Note over E: the learner chooses one of the two
    end
```

Closed in the middle, or without a connection: the text is still in
`localStorage` and is sent at the next chance (`webui/src/lib/learn/draft.svelte.ts`).

## Other devices

Every visible page of a member keeps `LiveService.Watch` open
(`webui/src/lib/live.svelte.ts`). A save or a success is sent to every page of
the account. A page with nothing unsaved takes the new code over; one with
typed text asks, as above. The stream starts with `ready`, and after each
`ready` the page reads again what it shows, so a gap (sleep, lost connection,
restart) heals itself. Details: [spec 007](../specs/007-live-sync/plan.md).

## A call from outside to inside

1. **HTTP:** a request from a page of another site is refused
   (`Sec-Fetch-Site`, `Origin`); requests over 1 MiB too.
2. **Interceptor:** finds out who calls and lets them through if they may. The
   actor, member or guest, goes into the context.
3. **rpc:** protobuf into plain values. Decides nothing.
4. **Service:** loads with the actor, compares the version, lets the aggregate
   decide, saves.
5. **rpcx:** turns a refusal into a Connect code with its text. Any other
   error is logged, and the caller reads "internal error".

| Kind of refusal | Connect code |
|---|---|
| invalid | `invalid_argument` |
| not found, or somebody else's | `not_found` |
| not signed in | `unauthenticated` |
| not allowed | `permission_denied` |
| taken | `already_exists` |
| wrong state | `failed_precondition` |
| changed in the meantime | `aborted` |
| limit reached | `resource_exhausted` |

## Who may call what

Every call is in one of three classes (`internal/account/rpc/rpc.go`); a new
one is for members only until somebody puts it into a list.

| Class | Calls |
|---|---|
| public | signing in, registering, passwords, `GetSite` |
| open to guests | courses, exercises, solutions, running code, completing lessons, the example of a design task and ticking it done |
| members only | everything else |

A **guest** is a browser without a session. Looking around leaves no trace;
the first run, completed lesson or ticked design task sets the cookie
`katalab_guest` and makes a row in `guests`. The
server keeps only what a guest has solved, the code stays in `localStorage`
(`webui/src/lib/learn/guest.ts`). After signing in, both move into the account;
where the account has other code, the learner chooses.

## Signing in

E-mail and password, argon2id (19 MiB, 2 passes), Google, or the operator's own
identity provider. The session is a random token in an `HttpOnly`,
`SameSite=Lax` cookie for 30 days; the database keeps only its SHA-256. Ten
wrong passwords for one e-mail from one address mean waiting 15 minutes. Those
counts live in memory, so they assume one process. A new password ends all
other sessions.

- **Registering** stores name and password hash with the hash of a token in
  `mail_links`. The account exists only after the link in the mail was used.
- **Nobody learns who has an account.** Registering and asking for a password
  always answer the same and always send one mail; only its text differs.
- **Google:** authorisation code flow with PKCE. State, nonce and verifier are
  in a cookie for ten minutes. The addresses under `/auth/google/` and
  `/auth/idp/` are the only plain HTTP ones besides the probes and the web app.
  A connected account is found by Google's `sub`, never by its address. The
  first time, the address decides, if `Identity.SpeaksForAddress` says that
  Google knows who owns it today: `@gmail.com`, or `email_verified` with `hd`
  (a Workspace). Then the account hears of it by mail, with a link that undoes
  it. For any other address, `email_verified` only means that Google checked it
  once, so its owner types in a code (spec 013):

```mermaid
flowchart TD
    G[back from Google] --> S{sub known?}
    S -- yes --> In[signed in]
    S -- no --> V{Google speaks<br/>for the address?}
    V -- yes --> J{account with<br/>this address?}
    V -- "no: code by mail, /google" --> C{code, in the browser<br/>that began?}
    C -- yes --> J
    C -- no --> No[nothing happens]
    J -- none --> New[new account] --> In
    J -- without Google --> L[connected] --> In
    J -- with another Google account --> R[refused]
```

- **The code** counts only together with a token in a cookie of the browser
  that began; `mail_links` has the hash of both. With a link instead, a click
  of who reads the mail would connect a stranger's Google account. Whether
  there is an account is looked up after the code, so nothing before it tells.
- **What goes wrong at Google** comes to the sign-in page as a short name, whose
  words are in `webui/src/lib/google.ts`: a text in the address is never shown.
  The same for the identity provider, in `webui/src/lib/idp.ts`.

### The operator's own identity provider

Any OpenID Connect provider ([spec 014](../specs/014-own-provider/spec.md),
settings `KATALAB_IDP_*`); Jean's is idp. It opens accounts and never makes or
finds one: a person is known by issuer and `sub`, and KataLab asks it for nothing
else. So who controls the provider, or registers an address there, gets only
into accounts whose owners have connected it.

```mermaid
flowchart TD
    A[Account: Connect] -- "signs in there anew" --> C["code by mail to the address<br/>of the KataLab account, /idp"]
    C -- "code, in the browser<br/>and the session that began" --> L[connected]
    B[button on the sign-in page] --> S{issuer and sub<br/>known?}
    S -- yes --> In[signed in]
    S -- no --> No[sign-in page says<br/>how to connect]
```

- **Checked:** state (once, for 15 minutes, in the browser that began), `iss` of
  the answer, and the ID token with its signature, issuer, audience, expiry and
  nonce.
- **If it is gone,** the button leads back to the sign-in page, which says so.
  Its description is asked for again after a minute, so this shows quickly.
  Nothing else asks it anything, also not the start of the service.
- **Disconnecting** ends all other sessions and is refused if there is no other
  way in. A sign-out at the provider ends no session here.

## The waiting line

`Line` in `internal/run/line.go` holds every rule: members first, a guest after
three members at most, a quarter of the places never for guests.

```mermaid
flowchart TD
    F[a place is free] --> M{member waits?}
    M -- no --> G{guest waits and<br/>guests below their share?}
    M -- yes --> P{such a guest waits and<br/>three members passed?}
    P -- no --> RM[member runs]
    P -- yes --> RG[guest runs]
    G -- yes --> RG
    G -- no --> E[the place stays free]
```

The estimate plays the same rules on with the usual time of each language. A
test compares it with what then happens.

## The web app

No layers. `src/lib/api.ts` is the only place that makes clients;
`src/lib/<module>/` holds what its pages share, with pure functions and their
tests; `src/routes/` holds the pages. The app decides nothing the backend
does not check again. `src/lib/gen` and `src/lib/components/ui` are not
written by hand, except for the no-fill attributes of the fields.

Design: `src/colours.css`, `src/app.css` and `src/lib/silk/` ([design.md](design.md)).

## A new module

1. Contract in `proto/katalab/v1/<module>.proto`, then `npm run gen`.
2. Core: rules with their tests first, then ports, then use cases.
3. Migration and store, with the test that nobody reaches another account's
   rows.
   The queries go into `<module>/pg/query.sql`, plus one entry in
   `backend/sqlc.yaml`; `npm run gen` writes the code.
4. `rpc`, then one line in the wiring.
5. API tests in `webui/tests/api`, then the pages.


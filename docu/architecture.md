# Architecture

One binary serves the API, the probes and the web app and talks to one
PostgreSQL database. The rules behind this page are principle II of the
constitution (`.specify/memory/constitution.md`).

```mermaid
flowchart LR
    B[Browser<br/>webui/]
    subgraph service[katalab, one process]
        RPC[rpc<br/>protobuf ↔ core]
        subgraph core[Core: no SQL, no HTTP, no protobuf]
            SVC[Service<br/>use cases]
            AGG[Notice<br/>rules and states]
            PORTS{{Ports<br/>Store, Sender}}
        end
        PG[pg<br/>SQL]
        HOOK[webhook<br/>HTTP]
    end
    DB[(PostgreSQL)]
    W[Webhook]

    B -- Connect, session cookie --> RPC --> SVC --> AGG
    SVC --> PORTS
    PG -. implements .-> PORTS
    HOOK -. implements .-> PORTS
    PG --> DB
    HOOK --> W
```

Arrows of use point inwards: adapters know the core, the core knows nobody.
The wiring is in one place and is the only code that knows everything.

Code of strangers runs in a second service, `katalab-runner`, and never in
this one: [runner.md](runner.md).

## Where things are (Go)

| Package in `backend/` | Does |
|---|---|
| `cmd/katalab` | `serve`, `migrate`, `create-admin`, `healthcheck` |
| `internal/server` | the wiring: adapters into services, services into the mux, security headers, cross-origin check |
| `internal/kernel` | errors with a kind, the actor, clock and ids |
| `internal/notice` | core of the example: `notice.go` (aggregate), `service.go` (use cases), `ports.go` |
| `internal/notice/pg`, `webhook`, `rpc` | its adapters. In `pg`, `query.sql` holds the SQL, sqlc writes `query.sql.go` and `sqlc_*.go` from it, and `store.go` translates between those and the core |
| `internal/run` | core of checking solutions: `line.go` (aggregate: who runs, who waits, fairness), `run.go` (use case, ports `Runner` and `Catalogue`). Keeps nothing in the database |
| `internal/run/rpc`, `catalogue` | its adapters; `rpc` also holds the client that calls the runners |
| `internal/check` | core of the runner: commands, verdict, limits. `docker` makes the sandboxes, `rpc` serves the backend |
| `cmd/katalab-runner` | the runner service |
| `exercises` | the exercises with their solutions |
| `internal/account` | core of signing in: passwords, sessions, throttle. No aggregate, because an account has no states |
| `internal/account/pg`, `rpc` | its adapters; `rpc` also holds the interceptor that demands a session |
| `internal/platform` | serves every module and knows none: `config`, `db` with the migrations, `password`, `rpcx` (error mapping), `webui`, `testdb` |
| `internal/arch_test.go` | the dependency rule as a test |
| `gen` | generated from `proto/` |

The aggregate keeps its fields closed (`type Notice struct{ d Data }`).
`Data()` hands out a copy, `Restore` is for stores. So a state can only change
through a method.

The architecture test reads the source files itself instead of running
`go list`. `go test` caches results and knows only the files a test opens
itself; with `go list` it kept answering "ok" after a forbidden import had
been added.

## A notice's life

```mermaid
stateDiagram-v2
    [*] --> draft: create
    draft --> draft: edit
    draft --> approved: approve
    approved --> sending: send
    failed --> sending: send again
    sending --> delivered: answer 2xx
    sending --> failed: anything else
    sending --> sending: send again, after two minutes
    delivered --> [*]
```

## Sending without an open transaction

A webhook can take ten seconds. Holding a row lock for that long blocks
others, and a crash would lose whether it was sent. So sending takes three
steps, and the state `sending` is the lock:

```mermaid
sequenceDiagram
    participant U as Browser
    participant S as Service
    participant D as PostgreSQL
    participant W as Webhook
    U->>S: SendNotice(id, version 3)
    S->>D: save "sending" if the version is still 3
    Note over S,D: a second click finds version 4 and gets "aborted"
    S->>W: POST, Idempotency-Key: id
    W-->>S: 200
    S->>D: save "delivered"
    S-->>U: notice, version 5
```

- The result is noted even if the browser goes away in between.
- If the service stops in between, the notice stays `sending`. After two
  minutes it counts as *stalled*: the app says that nobody knows whether it
  arrived, and a person decides about sending it again.
- The receiver gets the same `Idempotency-Key` every time.

## A call from outside to inside

1. **HTTP:** a request from a page of another site is refused
   (`Sec-Fetch-Site`, `Origin`); requests over 1 MiB too.
2. **Interceptor:** no session, no call. Only `SignIn` is public. The actor
   goes into the context.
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

## Signing in

E-mail and password, argon2id (19 MiB, 2 passes). The session is a random
token in an `HttpOnly`, `SameSite=Lax` cookie for 30 days; the database keeps
only its SHA-256. Ten wrong passwords for one e-mail from one address mean
waiting 15 minutes. That count lives in memory, so it assumes one process. A
new password ends all other sessions. Organisations, roles and single sign-on
are left to the projects that need them.

## The web app

No layers. `src/lib/api.ts` is the only place that makes clients;
`src/lib/<module>/` holds what its pages share, with pure functions and their
tests; `src/routes/` holds the pages. The app decides nothing the backend
does not check again. `src/lib/gen` and `src/lib/components/ui` are not
written by hand, except for the no-fill attributes of the fields.

Themes: `src/themes.css` (see `docu/development.md`).

## A new module

1. Contract in `proto/katalab/v1/<module>.proto`, then `npm run gen`.
2. Core: rules with their tests first, then ports, then use cases.
3. Migration and store, with the test that nobody reaches another account's
   rows.
   The queries go into `<module>/pg/query.sql`, plus one entry in
   `backend/sqlc.yaml`; `npm run gen` writes the code.
4. `rpc`, then one line in the wiring.
5. API tests in `webui/tests/api`, then the pages.

When the project has its own modules, delete `notice` everywhere; it is only
an example.

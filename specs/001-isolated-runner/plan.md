# Implementation Plan: Isolated Runner

**Branch**: `001-isolated-runner` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/001-isolated-runner/spec.md`

## Summary

A learner's source text goes from the backend to a runner, a second Go
program. The runner starts one gVisor sandbox per run, compiles, tests, lints
and runs the text in it with fixed commands, and answers with a verdict. The
backend keeps the waiting line and the limits per account and tells the
browser over one stream where the run stands. [research.md](research.md) holds
the measurements: about 1.7 s for Rust and 0.6 s for C on Jean's PC.

```mermaid
flowchart LR
    B[Browser] -- CheckSolution, stream --> K
    subgraph app[katalab]
        K[run: waiting line,<br/>limits per account] --> C[exercises]
    end
    K -- Check, bearer token --> R
    subgraph stack[runner stack, own memory and CPU limit]
        R[katalab-runner<br/>verdict, time, output]
        R -- socket in a shared volume --> D[sandbox-host<br/>own Docker daemon]
        D --> S1[gVisor sandbox<br/>no network]
        D --> S2[gVisor sandbox<br/>no network]
    end
```

## Technical Context

**Language/Version**: Go 1.27 (backend and runner, one module)

**Primary Dependencies**: Connect v2; new: `github.com/moby/moby/client` 0.6, only in the runner's adapter

**Storage**: none for this feature

**Testing**: `go test` with a real runner stack, `webui/tests/api` through the contract

**Target Platform**: Linux (`public`, Ubuntu 26.04, 6 processors); development on Windows with Docker Desktop

**Project Type**: web service plus one internal service

**Performance Goals**: 95 % of normal runs under 3 s on an idle system (SC-001)

**Constraints**: 512 MB per sandbox; `public` has 6 GB of memory, 12 GB are possible

**Scale/Scope**: about ten exercises, two languages, 2 to 8 runs at a time, 20 learners at once

## Constitution Check

*Checked before research and again after the design.*

| Principle | Result |
|---|---|
| I. Simple | The runner is the one allowed second service. No queue server, no table, no pool of warm sandboxes. `sandbox-host` is an extra container: see Complexity Tracking |
| II. Core without technology | `run` and `check` are modules with a core; Docker, HTTP and protobuf are adapters. Time and ids come in as values |
| III. Contract | `RunService` in `proto/katalab/v1`; the internal one in its own package `katalab.runner.v1`, which no browser reaches |
| IV. Nothing trusted | `CheckSolution` needs a session; the runner needs a token and repeats the check of size and encoding |
| V. Real tests | Docker and gVisor are real in the tests, no mocks |
| VI. Dependencies | newest version looked up on 2026-12-13 |
| VII. Hostile code | gVisor named in every start, readiness check, no fallback, hostile programs as tests |

The architecture test allows protobuf in `rpc` packages only. So the client
that calls the runner lives in `run/rpc`, next to the handler, and no rule is
widened.

## Project Structure

### Documentation (this feature)

```text
specs/001-isolated-runner/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/run.proto, runner.proto
├── checklists/requirements.md
└── tasks.md              # next, /speckit-tasks
```

### Source Code (repository root)

```text
proto/katalab/v1/run.proto
proto/katalab/runner/v1/runner.proto
backend/
├── cmd/katalab/                 # unchanged
├── cmd/katalab-runner/          # serve, healthcheck, bench; wiring of the runner
├── exercises/                   # the small set, with solutions and licences
└── internal/
    ├── run/                     # core: Run, waiting line, limits; ports Runner, Catalogue
    │   ├── rpc/                 # handler for the browser, client for the runner
    │   └── catalogue/           # reads the embedded exercises
    └── check/                   # core of the runner: steps, verdict; port Sandbox
        ├── docker/              # gVisor sandboxes; hostile_test.go
        └── rpc/                 # handler, token
docker/
├── sandbox-host/Dockerfile      # docker:29-dind + gVisor, fixed version and checksum
├── sandbox/Dockerfile           # what is in the sandbox: rustc, clippy, gcc
└── runner/Dockerfile
compose.yml                      # + sandbox-host, runner
webui/tests/api/run.test.ts
docu/runner.md                   # how it works, how to operate it
```

**Structure Decision**: Both programs share one Go module, so contract and
limits exist once. The example module `notice` is removed when `run` works.
There is no page yet: the editor is spec 002, and this one is proven through
the contract.

## Order of work

1. Sandbox host and sandbox image, started by compose, with the readiness check.
2. `check` with its Docker adapter and the hostile programs. **Nothing else
   goes on before they pass.**
3. Runner service with token, then `run` with waiting line and limits.
4. API tests, second runner (User Story 4), `bench`, documentation.
5. Deployment on `public`. Each step there needs Jean's word: raising the
   memory of the VM (restart), repo on Gitea, secrets, edgegate.

## Risks

- **Time on `public`:** it is not measured yet, and its processor may be slower than the PC's. An exercise with
  tests compiles twice. If SC-001 fails, the first lever is a second processor
  per sandbox, the next one warm sandboxes.
- **Escape from gVisor:** possible in principle, as from any sandbox. An
  attacker would then be root in a privileged container on `public`, next to
  Gitea. Countermeasures: fixed and regularly updated gVisor version, no
  network, sign-in required. If KataLab gets many strangers as users, the
  runner stack moves to a machine of its own; that is configuration only
  (FR-015).
- **Fork bomb:** it ended in the trial, but without a message, and further
  commands in the same sandbox may fail. The runner must treat that as
  *program failed*, not as its own error.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| Own Docker daemon in a privileged container (`sandbox-host`) | gVisor must be loaded into a daemon, and development, CI and `public` should behave the same | Using the daemon of `public` saves a container, but hands the runner a socket that is root over Gitea and all other services |

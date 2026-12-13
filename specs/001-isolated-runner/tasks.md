# Tasks: Isolated Runner

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/](contracts/)

**Tests**: demanded by principle V and by the spec (SC-002, SC-004). The
runner is tested through its own contract, so the same tests run from Windows,
Linux and later against `public`.

## Phase 1: Sandbox host

- [x] T001 [US2] Sandbox root file system (rustc, clippy, gcc, `clings.h`) and Docker daemon with gVisor, fixed versions and checksums, in `docker/sandbox-host/`
- [x] T002 [US2] `compose.yml`: `sandbox-host` without network, with a memory and processor limit; socket in a shared volume
- [x] T003 [US1] The test set with solutions and licences in `backend/exercises/`

## Phase 2: Checking in a sandbox (blocks everything after it)

- [x] T004 [US1] Core `backend/internal/check/`: steps per language, verdict, output budget; plain tests
- [x] T005 [US2] Adapter `backend/internal/check/docker/`: start, run commands, memory verdict, remove, prove gVisor, remove leftovers at the start
- [x] T006 [US4] Internal contract `proto/katalab/runner/v1/runner.proto`, handler with token in `backend/internal/check/rpc/`
- [x] T007 [US4] `backend/cmd/katalab-runner/` (serve, healthcheck), its image, settings
- [x] T008 [US2] Hostile programs, `backend/internal/check/rpc/hostile_test.go`
- [x] T009 [US1] Every exercise: solution solved, original not, `backend/internal/check/rpc/exercises_test.go`

**Checkpoint**: the hostile programs pass. Nothing below starts before that.

## Phase 3: From the browser

- [x] T010 [US3] Core `backend/internal/run/`: waiting line, one run per account, limits, choice of the runner; plain tests
- [x] T011 [US1] Catalogue adapter `backend/internal/run/catalogue/`
- [x] T012 [US1] `proto/katalab/v1/run.proto`, streaming handler and runner client in `backend/internal/run/rpc/`; wiring, settings
- [x] T013 [US1] [US2] [US3] Acceptance scenarios in `webui/tests/api/run.test.ts`

## Phase 4: Several runners, measuring, documentation

- [x] T014 [US4] Two runners, one lost: test and compose profile
- [x] T015 `TestSpeed` in `backend/internal/check/rpc/`, to be run against any machine (instead of a command `bench`)
- [x] T016 `docu/runner.md`, `docu/architecture.md`, `docu/configuration.md`, `docu/development.md`, `CLAUDE.md`

## Open

- [ ] T017 On `public`: hostile programs and `TestSpeed`. SC-001, SC-003 and
  SC-005 are only proven on Jean's PC so far.
- [ ] T018 CI: the runner's tests need a privileged container on the Gitea
  runner, and `image.yml` has to build the two new images.

## Not in this list

- Deployment on `public` (repo, secrets, edgegate): on Jean's word.
- Removing the example module `notice`: with spec 002, which brings the first
  pages of our own to put in its place.

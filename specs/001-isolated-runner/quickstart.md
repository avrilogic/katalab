# Quickstart: how to see that it works

Needs Docker. The first start builds the images of the runner and downloads
gVisor and the Rust toolchain (about 1.5 GB).

```sh
docker compose up -d --build db sandbox-host runner
curl http://localhost:8821/readyz        # "ok" once a sandbox with gVisor has started
```

## 1. The exercises

```sh
cd backend && KATALAB_TEST_REQUIRE_RUNNER=1 go test ./internal/check/rpc/
```

Every solution in `backend/exercises/` is `solved`, every unsolved original is
not (SC-004).

## 2. The hostile programs

The same command runs `internal/check/rpc/hostile_test.go`: endless loop,
memory, fork bomb, full disk, endless output, network, files of the host,
attack while compiling, process left behind. Each has the expected verdict,
and afterwards no container is left (SC-002).

## 3. As a learner

```sh
cd webui && KATALAB_BIN=../backend/bin/katalab.exe npm run test:api
```

Covers the acceptance scenarios: waiting, cancelling, limits per account and
refusal without a session. A lost runner is tested in
`backend/internal/run/run_test.go`.

## 4. On the target machine

The same tests with `KATALAB_TEST_RUNNER_URL` and `KATALAB_TEST_RUNNER_TOKEN`.
`go test -run Speed -v ./internal/check/rpc/` prints the times, alone and with
all places taken. SC-001 and SC-003 count on `public`, not
on a PC.

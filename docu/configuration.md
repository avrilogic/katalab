# Configuration

Everything comes from the environment. A wrong value stops the start instead
of being ignored.

| Variable | Default | Meaning |
|---|---|---|
| `KATALAB_DATABASE_URL` | required | `postgres://user:password@host:5432/katalab` |
| `KATALAB_ADDR` | `:8820` | address and port to listen on |
| `KATALAB_COOKIE_SECURE` | `true` | send the session cookie over HTTPS only; `false` for plain HTTP in development |
| `KATALAB_TRUST_PROXY` | `false` | take the client's address from the last `X-Forwarded-For` entry; only behind a proxy that sets it (edgegate) |
| `KATALAB_WEBHOOK_HOSTS` | empty | host names notices may be sent to, separated by commas; empty allows none |
| `KATALAB_RUNNERS` | empty | addresses of the runners, separated by commas, e.g. `http://runner:8821`; empty means that no code runs |
| `KATALAB_RUNNER_TOKEN` | required with runners | secret shared with the runners, at least 32 characters |

Certificates of an internal CA: set `SSL_CERT_FILE` to a PEM file that holds
them.

## The runner (`katalab-runner`)

What the runner is: [runner.md](runner.md).

| Variable | Default | Meaning |
|---|---|---|
| `KATALAB_RUNNER_TOKEN` | required | the same secret as in the backend |
| `KATALAB_RUNNER_ADDR` | `:8821` | address and port to listen on |
| `KATALAB_RUNNER_CAPACITY` | `8` | runs at the same time; the sandbox host needs capacity × memory + 1 GB |
| `KATALAB_RUNNER_MEMORY_MB` | `512` | memory of one sandbox, no swap |
| `KATALAB_RUNNER_CPUS` | `1` | processors of one sandbox |
| `KATALAB_RUNNER_PROCESSES` | `128` | processes of one sandbox |
| `KATALAB_RUNNER_DISK_MB` | `64` | size of `/tmp`, the only place to write; counts as memory too |
| `KATALAB_RUNNER_BUILD_SECONDS` | `10` | for compiling, tests and lints together |
| `KATALAB_RUNNER_RUN_SECONDS` | `10` | for running the program |
| `KATALAB_RUNNER_OUTPUT_KB` | `64` | output of all steps together |
| `KATALAB_RUNNER_NAME` | `runner` | must differ if two runners share a sandbox host |
| `KATALAB_RUNNER_DOCKER_HOST` | `unix:///run/sandbox/docker.sock` | the sandbox host's daemon |

A source text may have 64 KiB, an account 30 runs a minute, the line 100
places. These are constants in `backend/internal/run`.

## Commands

| Command | Does |
|---|---|
| `katalab serve` | brings the database up to date and serves |
| `katalab migrate` | only brings the database up to date |
| `katalab create-admin --email E --name N` | adds an admin and prints the first password, once |
| `katalab healthcheck` | asks `/readyz`; for the container |

`/healthz` answers as long as the process runs, `/readyz` only with a working
database.

## First start of a deployment

1. Create the database and its user, set `KATALAB_DATABASE_URL`.
2. Start the image; it migrates by itself.
3. `docker exec <container> /katalab create-admin --email … --name …`, sign in
   and change the password.

# The runner

`katalab-runner` compiles and runs what learners write. The backend never
does. Why it is built this way: `specs/001-isolated-runner/research.md`.

```mermaid
flowchart LR
    K[katalab<br/>line, limits per account] -- Connect, bearer token --> R
    subgraph stack[one stack, with a limit for memory and processors]
        R[katalab-runner<br/>no rights, read-only]
        R -- socket in a shared volume --> D[sandbox-host<br/>Docker daemon, privileged,<br/>no network]
        D --> S1[sandbox under gVisor]
        D --> S2[sandbox under gVisor]
    end
```

## One run

1. The runner starts a container under gVisor: user `nobody`, no network, no
   capabilities, read-only files, 64 MB in `/tmp`, limits for memory,
   processor and processes.
2. The source goes in through standard input of the first command. The
   commands are fixed per language (`backend/crates/core/src/check`).
   - **Rust**, like Rustlings 6.5: build, tests, Clippy, run. Called without
     `cargo`, which would take ten times as long.
   - **C**, like a-hariti/clings: `gcc` with its warnings as errors and with
     the address and undefined-behaviour sanitizers, then run.
   - **Go** (spec 009): `go build`, `go vet`, run. The sandbox can write only
     64 MB and has no network, so the image brings a build cache of the whole
     standard library, read-only; building takes a fifth of a second. `go vet`
     has the facts of the packages solutions usually import; an unusual
     import fails there with "not in std". No cgo.
   - **C++** (spec 009): `g++` of the same suite as gcc, C++23, warnings as
     errors, the address and undefined-behaviour sanitizers, then run. It adds
     about 60 MB to the image.
   - **Python** (spec 009): Python 3 of Debian with its standard library only,
     isolated (`-I`), no bytecode files. Compiling the text first turns a
     syntax error into "does not compile".
   - **Assembly** (spec 011): `as` of binutils in Intel syntax without `%`
     before registers, then `ld` for a program of its own (`_start`, no C
     library) or `gcc -no-pie` with the exercise's `harness.c`. The program
     runs under `/opt/katalab/asmrun` (`docker/sandbox-host/asmrun.c`), which
     traces it with `ptrace`: a crash is named with its signal, the address,
     the line of `exercise.s` and its text, and `expected_exit.txt` and
     `expected_output.txt` are compared. `ptrace` works under gVisor as user
     `nobody` without capabilities (proven 2026-12-18); the program cannot
     attach to its tracer, and if it kills it, it dies with it.
   - **Show the assembly** (spec 011, story 3): a job with `assembly` set to
     0, 1 or 2 is compiled to Intel syntax and never run: C with the flags of
     its run but without the sanitizers and `-Werror`, Rust with
     `--emit=asm`. Debug sections are cut in the sandbox with `awk`; the
     listing comes back in its own field with 512 KiB of its own, apart from
     the 64 KiB of output.
   Input files of an exercise go in together with the source, and a few C
   exercises name warnings that do not count. `tokio` is prebuilt.
3. The first command that fails decides the verdict. Time and output are
   watched by the runner, memory by the kernel.
4. The container is removed, whatever happened.

## What protects the machine

| Layer | Against |
|---|---|
| gVisor: submitted code talks to a kernel in user space | attacks on the host's kernel |
| no network, for the sandbox and for the sandbox host | attacks on other services, spam, mining pools |
| own Docker daemon instead of the machine's | a runner that was taken over has no socket of the machine's Docker |
| limits per sandbox and for the whole stack | exhausting the machine |
| proof of gVisor every minute, no fallback | a wrong configuration that nobody notices |

**What remains:** the sandbox host is a privileged container. Whoever breaks
out of gVisor is root there and can reach the machine's disks. With few and
known users that is acceptable (Jean, 2026-12-13). With `KATALAB_GUESTS` or open
registration strangers run code, so the stack stands on a machine of its own.

## Operating it

- `/readyz` answers `ok` only while sandboxes provably run under gVisor.
  Otherwise the log says why, and learners read "not available at the moment".
- The log has one line per run with verdict and time: in the backend with the
  exercise, the time waited and the length of the line. Source texts and
  output are never logged.
- **Another runner:** start the stack elsewhere with the same token and add
  its address to `KATALAB_RUNNERS`. The least busy one gets the next run. One
  that is lost gets none until it answers again; its runs end with "please run
  it again". The log of the backend names it and the reason, once until it is
  back. To try it out: `docker compose --profile two up -d`.
- Jean's installation: [deployment.md](deployment.md).
- **Between machines** the connection needs TLS or WireGuard; the token and
  the source texts would otherwise be readable. (Not on a bridge that only the two share.)
- **Updating gVisor, Rust or gcc:** versions and checksum are in
  `docker/sandbox-host/Dockerfile`. Rebuild, then run the hostile programs.
  Look for a new gVisor every month; it is what everything rests on.
- The sandbox host brings its file system along and needs no registry. It
  takes about 3 GB of disk; Go and its cache add about 360 MB, Python about
  50 MB (2026-12-17).

## Measured

On Jean's PC, 2026-12-13, time of a whole run at the runner:

| | alone | eight at once |
|---|---|---|
| Rust with tests | 1.8 s | 3.8 s |
| Rust without tests | 1.1 s | 2.0 s |
| C | 0.6 s | 1.5 s |

```sh
cd backend && cargo test -p katalab-runner --test exercises speed -- --ignored --nocapture
```

## Known limits

- A fork bomb or a full disk ends as "program failed", without naming the
  limit.
- After a fork bomb under load Docker can need ten seconds to end a sandbox;
  its place is taken for that long.

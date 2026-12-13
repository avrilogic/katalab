# Research: Isolated Runner

Measured on 2026-12-13 on Jean's PC (Docker Desktop, WSL 2), in a disposable
Docker-in-Docker container with gVisor `release-20261207.4`, one processor and
512 MB per run. The target machine `public` is still to be measured.

## R1. Isolation: gVisor

**Decision:** gVisor (`runsc`, platform systrap) as a Docker runtime. Agreed
with Jean on 2026-12-13.

**Rationale:** Submitted code talks to a kernel in user space, not to the one
of the host. It needs no virtual machine, no guest kernel and no root file
system of our own. What the trial showed:

| Hostile program | Result |
|---|---|
| endless loop | stopped by our time limit |
| memory without end | killed at 512 MB; Docker reports `OOMKilled` |
| disk without end | "No space left on device" at the size of `/tmp` |
| fork bomb | ended, no process left; no readable message |
| connections to the internet, the LAN, the Docker host | "Network is unreachable" |
| connection to 127.0.0.1 | refused, nothing there |
| `include_str!("/etc/shadow")` while compiling | "Permission denied"; it would be the file of the image, not of the host |
| environment, kernel | only values of the image; `/proc/version` names gVisor (`4.19.0-gvisor`) |

| Time in ms (median of 3) | Rust | C |
|---|---|---|
| start sandbox | 176 | 164 |
| copy source | 79 | 74 |
| compile | 701 (plain container: 211) | 226 (119) |
| lints | 595 (222) | – |
| run | 68 | 55 |
| remove | 118 | 119 |
| **total** | **1724** (970) | **626** (625) |

Eight Rust runs at once took 2.4 s together.

**Alternatives:** Firecracker isolates more strongly, but needs a guest
kernel, a root file system, an agent in the guest and nested virtualisation.
`public` has `/dev/kvm`, so it stays possible; the port `Sandbox` (see plan)
is where it would go in. Plain containers share the host's kernel and are
forbidden by principle VII.

## R2. Where the sandboxes' Docker runs

**Decision:** The runner brings its own Docker daemon (`docker:29-dind` plus
gVisor), as one stack of two containers: `runner` and `sandbox-host`.

**Rationale:**
- The daemon of `public` stays untouched, and the runner never holds its
  socket. Whoever has that socket is root over Gitea and every other service.
- Development on Windows, CI and production use the same stack; Docker Desktop
  itself cannot load gVisor easily.
- The stack as a whole gets a limit for memory and processors, so all
  sandboxes together cannot starve the machine.

**Price:** `sandbox-host` is a privileged container. It executes no submitted
code outside gVisor and is reachable only by the runner, over a socket in a
shared volume, not over the network. `public` runs the Gitea CI the same way.

**Alternatives:** gVisor in the daemon of `public` (one container less, but a
change of a shared machine and its socket in our hands). Calling `runsc`
without Docker (image handling, cgroups and clean-up would be ours).

## R3. How a check runs

**Decision:** One sandbox per run, started with `sleep`; every step is a
`docker exec` with its own exit code and time limit. Fixed commands per
language, source through standard input. The sandbox is removed afterwards,
whatever happened.

**Rust**, as Rustlings 6.5 does it: build, tests (if the exercise has any),
Clippy with `--test` semantics, run. All must succeed. Some lints of
Rustlings' `Cargo.toml` always count; with `strict_clippy` every warning does.
`rustc` and `clippy-driver` are called directly: `cargo` in the sandbox built
the dependency again and took 17 s instead of 2.

**C**, as a-hariti/clings does it: `gcc` with `-std=c2x`, the warnings of its
Makefile, `-Werror` and `-fsanitize=address,undefined`, then run. The
sanitizers work under gVisor (0.5 s for compiling and running).

**Open, not needed for the test set:** A few Rustlings exercises use `tokio`.
The image holds it prebuilt; the right linker paths for a direct `rustc` call
are not found yet. To be solved before spec 002 brings all exercises.

## R4. Telling the verdict

**Decision:** The step that fails decides: build → *does not compile*, tests →
*tests failed*, lints → *lint failed*, run → *program failed*. Time and output
limits are enforced and noted by the runner itself. Memory comes from Docker's
`OOMKilled`, not from exit code 137, which a program can produce itself.

Process and disk limits cannot be told apart from an ordinary failure
reliably; the program sees the error, the verdict is *program failed*.

## R5. Knowing that the isolation works

**Decision:** At the start and every minute the runner starts a sandbox and
reads `/proc/version`. Without gVisor's signature it reports "not ready" and
refuses runs. The runtime is named in every start, so Docker cannot fall back
to `runc` silently.

## R6. Waiting line

**Decision:** In the memory of the backend, like the throttle of the sign-in.
A restart loses waiting runs; the learner presses "run" again. One backend
process is assumed, as everywhere in the template.

**Alternatives:** A table in PostgreSQL survives restarts, but a run is worth
two seconds. A message broker is excluded by principle I.

## R7. Answer to the browser

**Decision:** One server-streaming call: waiting (with position), running,
result. Closing the stream cancels the run. edgegate buffers answers, so the
response carries `X-Accel-Buffering: no`.

## R8. Dependency

`github.com/moby/moby/client` (v0.6.4, 2026-12-10), the successor of
`github.com/docker/docker`. Used only by the runner's Docker adapter. Calling
the `docker` command instead would put a second binary into the image and
make errors a matter of parsing text.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docu/assets/banner-dark.svg">
    <img alt="KataLab: Rust and C exercises, right in your browser" src="docu/assets/banner.svg" width="640">
  </picture>
</p>

<p align="center">
  A free coding trainer in the browser: Rustlings and Clings exercises without
  installing a toolchain, run in isolated runners on the server.
</p>

<p align="center">
  <a href="#features">Features</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#try-it">Try it</a> ·
  <a href="docu/README.md">Documentation</a> ·
  <a href="#licence-and-credits">Licence</a>
</p>

---

## Why

AI writes more and more of our code. That makes the concepts underneath more
important, not less: ownership and lifetimes, pointers and memory, what a
type really is. Somebody has to read what the model wrote and know when it is
wrong.

Small exercises like [Rustlings](https://github.com/rust-lang/rustlings) and
[Clings](https://github.com/a-hariti/clings) are a good way to learn that, but
they start with installing a toolchain. KataLab takes that step away: open
the page, read the task, fix the code, press <kbd>Ctrl</kbd>+<kbd>Enter</kbd>.

## Features

- **Courses, editor, progress.** Rustlings and Clings with their hints, a
  Monaco editor, compiler output and test results, and a belt that shows how
  far you are.
- **Isolated runners.** Submitted code is compiled and run on a separate
  machine, in a container under [gVisor](https://gvisor.dev/): no network,
  limited time, memory and processes ([runner](docu/runner.md)).
- **Guests without an account.** Start right away; your code stays in the
  browser. Signing in later takes it along.
- **Accounts.** E-mail and password, Google, or an OpenID Connect provider of
  your own. Your work is saved on the server and **synchronised across
  devices**; when two devices saved in between, you choose which version to keep.
- **Notifications.** What happens to your account and what is answered to your
  reports stands at the bell and comes by mail, as you choose ([notifications](docu/notifications.md)).
- **AI tutor.** Ask about an error, a selection or the next step. It points at
  lines, draws pictures of memory and lifetimes, but never hands out the
  solution. Admins choose providers, models and budgets ([tutor](docu/tutor.md)).
- **Explainers.** Twelve interactive pages on hard topics: ownership,
  lifetimes, padding, numbers, threads, linking and more ([explainers](docu/explainers.md)).
- **Light and dark.** One design with two sides: Windows 11 by day, Vista
  glass by night ([design](docu/design.md)).
- **Backups.** The database is dumped and encrypted every night, the last
  seven are kept ([deployment](docu/deployment.md#backup)).

## Screenshots

<p align="center">
  <img src="docu/assets/screenshots/courses.png" alt="The courses on the start page" width="800">
</p>

| An exercise with compiler output | The same by night |
|---|---|
| ![An exercise in the light theme, the compiler reports a type mismatch](docu/assets/screenshots/exercise-light.png) | ![The exercise in the dark theme](docu/assets/screenshots/exercise-dark.png) |

| The AI tutor explains an error | An explainer: ownership |
|---|---|
| ![The tutor explains why the code does not compile and marks line 2](docu/assets/screenshots/tutor.png) | ![The interactive explainer on ownership](docu/assets/screenshots/explainer-ownership.png) |

The screenshots are taken by a browser test against a local instance:
[development](docu/development.md#screenshots-of-the-readme).

## Architecture

```mermaid
flowchart LR
    B[Browser<br/>SvelteKit SPA] -- Connect RPC --> K[katalab<br/>Rust, one binary]
    K --> DB[(PostgreSQL)]
    K -- Check --> R[katalab-runner]
    R --> S[sandboxes<br/>under gVisor]
    K -- questions --> M[language models]
```

One Rust binary serves the API and the web app; a second service, the runner,
compiles and runs learners' code and nothing else. Details:
[architecture](docu/architecture.md).

| Part | What |
|---|---|
| `proto/` | the contract: Connect services, source of all generated code |
| `backend/` | Rust service with the web app built in, and the runner |
| `docker/` | images of the runner and of its sandbox host |
| `webui/` | SvelteKit 3 app |
| `docu/` | the [documentation](docu/README.md): [architecture](docu/architecture.md), [development](docu/development.md), [design](docu/design.md), [explainers](docu/explainers.md), [configuration](docu/configuration.md), [runner](docu/runner.md), [tutor](docu/tutor.md), [deployment](docu/deployment.md), [updates](docu/updates.md), [versions](docu/versions.md) |
| `specs/` | features, written with Spec Kit |

## Try it

```sh
docker compose --profile app up -d --build       # the first time takes minutes
```

Open http://localhost:8820 and start. Mails, for example after registering,
appear on http://localhost:8025. An admin, who can see and make accounts:

```sh
docker compose exec app /katalab create-admin --email me@example.test --name Me
```

## Work on it

[docu/development.md](docu/development.md)

## Licence and credits

Copyright (C) 2026 Jean Avril

KataLab is free software: you can redistribute it and/or modify it under the
terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version ([LICENSE](LICENSE), SPDX `AGPL-3.0-or-later`). If you run a
modified KataLab as a service, the AGPL asks you to offer its source code to
its users.

The exercises are not covered by this: they are taken unchanged from their
origins and keep their licences
([backend/exercises/README.md](backend/exercises/README.md)):

| Course | Origin | Licence |
|---|---|---|
| Rust | [rust-lang/rustlings](https://github.com/rust-lang/rustlings) | MIT, [`backend/exercises/rustlings/LICENSE`](backend/exercises/rustlings/LICENSE) |
| C | [a-hariti/clings](https://github.com/a-hariti/clings) | MIT, stated in its README; the project has no licence file |

Made from `jean/starter-template`; notifications and mails brought up to `0540a56`. Built with [Svelte](https://svelte.dev/), [shadcn-svelte](https://shadcn-svelte.com/),
[Monaco](https://microsoft.github.io/monaco-editor/), [Connect](https://connectrpc.com/),
[gVisor](https://gvisor.dev/) and the [Figtree](https://github.com/erikdkennedy/figtree) font.

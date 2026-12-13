# katalab

A free coding trainer in the browser: Rustlings and Clings exercises without
installing a toolchain, run in isolated runners on the server.

| Part | What |
|---|---|
| `proto/` | the contract: Connect services, source of all generated code |
| `backend/` | Go service with the web app built in |
| `docker/` | images of the runner and of its sandbox host |
| `webui/` | SvelteKit 3 app |
| `docu/` | [architecture](docu/architecture.md), [development](docu/development.md), [configuration](docu/configuration.md), [runner](docu/runner.md), [updates](docu/updates.md), [versions](docu/versions.md) |
| `specs/` | features, written with Spec Kit |

## Start

```sh
docker compose up -d db
cd webui && npm ci && npm run dev
```

and the backend next to it: [docu/development.md](docu/development.md).

Made from `jean/starter-template`. The module `notice` is its example; delete
it once there is a module of your own. Then write what this project is for
into the constitution (`.specify/memory/constitution.md`) and here.

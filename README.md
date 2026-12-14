# katalab

A free coding trainer in the browser: Rustlings and Clings exercises without
installing a toolchain, run in isolated runners on the server.

| Part | What |
|---|---|
| `proto/` | the contract: Connect services, source of all generated code |
| `backend/` | Go service with the web app built in |
| `docker/` | images of the runner and of its sandbox host |
| `webui/` | SvelteKit 3 app |
| `docu/` | [architecture](docu/architecture.md), [development](docu/development.md), [design](docu/design.md), [explainers](docu/explainers.md), [configuration](docu/configuration.md), [runner](docu/runner.md), [tutor](docu/tutor.md), [deployment](docu/deployment.md), [updates](docu/updates.md), [versions](docu/versions.md) |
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

Made from `jean/starter-template`. Where the exercises come from:
[backend/exercises/README.md](backend/exercises/README.md).

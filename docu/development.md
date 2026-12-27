# Development

Needs Node from 24 on and Docker for PostgreSQL.
Go: `go.mod` names the version; an older installed Go fetches it by itself
(`GOTOOLCHAIN=auto`, the default).

The module `idp-kit` comes from Jean's Gitea. Once per machine:

```sh
go env -w GOPROXY=https://code.jeanavril.com/api/packages/jean/go,https://proxy.golang.org,direct
go env -w GONOSUMDB=code.jeanavril.com   # the public checksum database cannot see it; go.sum has it all the same
```

## Run it

```sh
docker compose up -d db mail     # PostgreSQL on localhost:5436, mails on http://localhost:8025
docker compose up -d --build runner   # runs code, on localhost:8821; the first build takes minutes
cd webui && npm ci && cd ..
```

Settings for development, as a file `.env` (ignored by git) or in the shell:

```sh
KATALAB_DATABASE_URL=postgres://katalab:katalab@localhost:5436/katalab?sslmode=disable
KATALAB_COOKIE_SECURE=false
KATALAB_PUBLIC_URL=http://localhost:5173
KATALAB_GUESTS=true
KATALAB_REGISTRATION=true
KATALAB_SMTP_HOST=localhost:1025
KATALAB_SMTP_PLAIN=true
KATALAB_MAIL_FROM=KataLab <katalab@example.test>
KATALAB_RUNNERS=http://localhost:8821
KATALAB_RUNNER_TOKEN=development-only-runner-token-0000
KATALAB_SECRET_KEY=development-only-secret-key-00000000
```

```sh
cd backend
go run ./cmd/katalab create-admin --email me@example.test --name Me
go run ./cmd/katalab serve       # API on :8820
```

```sh
cd webui
npm run dev                      # web app on :5173, forwards the API to :8820
```

For the whole thing in one binary, `node scripts/webui.mjs` builds the web app
into the backend; then `go build`. The `Dockerfile` does the same.

## Tests

| What | Command | Needs |
|---|---|---|
| rules, stores, adapters, architecture | `go test ./...` in `backend/` | the database; without it the store tests are skipped, with `KATALAB_TEST_REQUIRE_DB=1` they fail |
| web app: view logic, colours, no-fill | `npm test` in `webui/` | nothing |
| exercises and hostile programs (`internal/check/rpc`) | `go test ./...` in `backend/` | the runner; without it they are skipped, with `KATALAB_TEST_REQUIRE_RUNNER=1` they fail |
| the pages in a real browser | `npm run test:browser` in `webui/` | the same as below, with the web app built in, and an installed Edge or Chrome (`KATALAB_BROWSER=chrome`); `KATALAB_SHOTS=<folder>` keeps screenshots |
| the pages around idp (`kept.test.ts`) | the same, with `KATALAB_TESTIDP_BIN=../backend/bin/testidp` | `go build -o bin/testidp ./cmd/testidp` in `backend/`: the test idp of idp-kit. It makes and drops a schema in `KATALAB_TEST_DATABASE_URL`. Without it they are skipped |
| user stories through the contract | `npm run test:api` in `webui/` | the database, the mail server and `KATALAB_BIN`, the built backend |

Tests use the database `katalab_test`. Each store test gets a schema of its
own. The API tests start the backend themselves on a free port and add a new
admin for every run:

```sh
cd webui
KATALAB_BIN=../backend/bin/katalab npm run test:api
```

The tutor's tests play the language model themselves (`tests/api/model.ts`); no
test needs a key or costs money.

## Generated code

`npm run gen` in `webui/` writes all of it (`scripts/gen.mjs`). Check in what
it changes; CI compares.

- **The contract:** `proto/` is the source; buf comes with the web app's
  packages.
- **The queries:** `query.sql` of each module is the source. sqlc compares it
  with the migrations, so a wrong column or type fails here. The first run builds sqlc and takes a minute or two.

## Exercises

`backend/exercises/` is written by `scripts/exercises.py` (Python 3.11) from
fixed commits of the collections. What has to be handled specially in a
collection stands in that script with its reason. After a change run the
exercises in the runner: `go test -run Exercises ./internal/check/rpc/`.

## Design

[design.md](design.md): colours, surfaces, the ribbon and the belts.

## Logo and icons

The marks are SVGs: `webui/static/mark.svg` (the app icon, also in the header)
and `webui/static/favicon-16.svg` (simpler, for 16 and 32 pixels). The banners
of the README are in `docu/assets/`. After changing a mark,
`node scripts/icons.mjs` renders `favicon.ico`, `favicon-32.png`,
`apple-touch-icon.png` and `icon-512.png` with Edge (`KATALAB_BROWSER=chrome`
for Chrome).

## Screenshots of the README

`webui/tests/browser/readme.test.ts` takes them, only when asked for, with the
variables of the browser tests and the runner up:

```sh
cd webui && KATALAB_README_SHOTS=../docu/assets/screenshots KATALAB_BIN=../backend/bin/katalab npm run test:browser -- readme
```

The tutor's answer in them comes from the language model the tests play
(`told` in `tests/api/model.ts`), not from a real provider.

## shadcn-svelte components

`npx shadcn-svelte add <name>` in `webui/`. Afterwards compare
`git diff package.json`: the tool writes the versions it knows and has put
`tailwind-variants` back to 3 before. A component with a field of its own
needs the no-fill attributes; the test says so.

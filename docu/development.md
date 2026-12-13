# Development

Needs Node from 24 on and Docker for PostgreSQL.
Go: `go.mod` names the version; an older installed Go fetches it by itself
(`GOTOOLCHAIN=auto`, the default).

## Run it

```sh
docker compose up -d db          # PostgreSQL on localhost:5436
docker compose up -d --build runner   # runs code, on localhost:8821; the first build takes minutes
cd webui && npm ci && cd ..
```

Settings for development, as a file `.env` (ignored by git) or in the shell:

```sh
KATALAB_DATABASE_URL=postgres://katalab:katalab@localhost:5436/katalab?sslmode=disable
KATALAB_COOKIE_SECURE=false
KATALAB_WEBHOOK_HOSTS=localhost
KATALAB_RUNNERS=http://localhost:8821
KATALAB_RUNNER_TOKEN=development-only-runner-token-0000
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

For the whole thing in one binary build the web app first and copy
`webui/build/` into the folder the backend embeds:
`backend/internal/platform/webui/dist/`.
The `Dockerfile` does the same.

## Tests

| What | Command | Needs |
|---|---|---|
| rules, stores, adapters, architecture | `go test ./...` in `backend/` | the database; without it the store tests are skipped, with `KATALAB_TEST_REQUIRE_DB=1` they fail |
| web app: view logic, themes, no-fill | `npm test` in `webui/` | nothing |
| exercises and hostile programs (`internal/check/rpc`) | `go test ./...` in `backend/` | the runner; without it they are skipped, with `KATALAB_TEST_REQUIRE_RUNNER=1` they fail |
| user stories through the contract | `npm run test:api` in `webui/` | the database and `KATALAB_BIN`, the built backend |

Tests use the database `katalab_test`. Each store test gets a schema of its
own. The API tests start the backend themselves on a free port and add a new
admin for every run:

```sh
cd webui
KATALAB_BIN=../backend/bin/katalab npm run test:api
```

## Generated code

`npm run gen` in `webui/` writes all of it (`scripts/gen.mjs`). Check in what
it changes; CI compares.

- **The contract:** `proto/` is the source; buf comes with the web app's
  packages.
- **The queries:** `query.sql` of each module is the source. sqlc compares it
  with the migrations, so a wrong column or type fails here. It knows the
  types of the core through `backend/sqlc.yaml` (`notices.state` becomes
  `notice.State`). The first run builds sqlc and takes a minute or two.

## Themes

`webui/src/themes.css` holds six themes, each light and dark: zinc, petrol,
violet, forest, tabletop, blue. `data-theme` on `<html>` picks one, the class
`dark` its dark side; the palette button in the header sets both and the
browser remembers it. `/themes` shows every component and all themes next to
each other.

- **Another default:** `defaultTheme` in `webui/src/lib/themes.ts` and
  `data-theme` in `webui/src/app.html`. A test checks that they agree.
- **A new theme:** two blocks in `themes.css` with what differs from zinc, one
  line in `themes.ts`. The test demands a contrast of 4.5 for every text.
- **Only one theme:** remove `ThemePicker` from the layout.

## shadcn-svelte components

`npx shadcn-svelte add <name>` in `webui/`. Afterwards compare
`git diff package.json`: the tool writes the versions it knows and has put
`tailwind-variants` back to 3 before. A component with a field of its own
needs the no-fill attributes; the test says so.

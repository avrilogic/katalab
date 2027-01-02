# katalab — notes for agents

What it is: README.md. Principles: `.specify/memory/constitution.md`; read it
before changing behaviour, above all principle II (the core knows no
technology). How the parts fit: `docu/architecture.md`.

## Rules

- Documentation, UI text and comments in English; Mermaid where a diagram
  helps.
- Commit and push only when Jean says so. Creating the repo, CI secrets and
  deployments follow the playbooks in `E:\code\context` and need Jean's word
  each.
- Features go through Spec Kit: `/speckit-specify`, `/speckit-plan`,
  `/speckit-tasks`, `/speckit-implement`.
- No secrets in the repo.
- Submitted code runs in the runner's sandboxes only (`docu/runner.md`). A
  change there needs the hostile programs of `backend/crates/runner/tests`,
  run with `KATALAB_TEST_REQUIRE_RUNNER=1`.
- Every input field gets the no-fill attributes (`webui/src/lib/no-fill.ts`).
- SvelteKit 3 or newer, never 2. Look up the newest major version before
  adding a dependency; exceptions go into `docu/versions.md`.
- If the architecture test fails, move the code. Do not widen the test.
- A rule belongs into the aggregate, not into a handler and not into SQL. A
  port method is named after what the module needs, not one per screen.
- Generated code (`webui/src/lib/gen`, `backend/crates/api/katalab.binpb`,
  `backend/crates/server/src/mail/colours.json`) is never edited; `npm run gen`
  writes it.
- `backend/exercises/<course>/` is written by `scripts/exercises.py`, never by
  hand. An exercise's id never changes: saved work hangs on it.
- `{@html}` only for texts out of `backend/exercises`, `backend/problems`,
  `backend/design` and the operator's legal
  texts; what a learner, a program or a language model wrote is text
  (`docu/tutor.md`). The formulas in them are `webui/src/lib/math/formulas.json`,
  written by `scripts/formulas.mjs` after a text with a formula changed
  (`docu/formulas.md`), never by hand.
- `webui/src/lib/explain/recorded.json` is written by `scripts/explainers.mjs`
  (`docu/explainers.md`), never by hand.
- A new call is for members only. Opening it to guests or everybody is a line in
  `backend/crates/server/src/account/rpc/session.rs` and a decision.
- SQL is written in the `pg` adapter of a module, with bind parameters, and
  nowhere else.
- After `npx shadcn-svelte add`, compare `git diff webui/package.json`: the
  tool writes older versions.
- Vulnerabilities and updates: skill `deps-update`, `docu/updates.md`.

## Checks before a commit

```sh
cd webui && npm run gen                       # changes nothing that is checked in
npm run check && npm test && npm run build
cd ../backend && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings
KATALAB_TEST_REQUIRE_DB=1 KATALAB_TEST_REQUIRE_RUNNER=1 cargo test --workspace && cargo build
cd ../webui && KATALAB_TEST_REQUIRE_RUNNER=1 KATALAB_BIN=../backend/target/debug/katalab npm run test:api   # Windows: katalab.exe
# after node scripts/webui.mjs and cargo build, with the same variables:
npm run test:browser
node scripts/deps.mjs audit                   # from the root
```

On Windows it is `cargo +stable-x86_64-pc-windows-msvc` (`docu/development.md`).
They need `docker compose up -d --build db mail runner` (PostgreSQL on
localhost:5436, mails on localhost:8025, the runner on localhost:8821). Repo
`jean/katalab` (private); a push to `master` rolls the app out
(`docu/deployment.md`), so push only when Jean says so. CI has no runner yet and skips
its tests.

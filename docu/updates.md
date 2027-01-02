# Updates and vulnerabilities

```mermaid
flowchart LR
    N[audit.yml<br/>every night] -- finds something --> I[Issue in this repo]
    R[Renovate] -- security at once,<br/>the rest on Mondays --> P[Pull request]
    I & P --> A[Agent with the skill<br/>deps-update]
    A -- checks, short report --> J[Jean merges]
    J --> D[Image, rollout]
```

| | Finds | Where |
|---|---|---|
| `node scripts/deps.mjs audit` | known vulnerabilities, indirect packages too, and crates of our own choice that are unmaintained | `audit.yml` every night and on every change of a lock file; by hand |
| `node scripts/deps.mjs outdated` | direct dependencies that are not the newest, also new major versions | by hand |
| Renovate | new versions, as pull requests | `renovate.json`; meant to run in a repo of its own, `jean/renovate`. Not set up yet (2026-12-12); until then `outdated` by hand |

The nightly run keeps one issue, "Known vulnerabilities in dependencies". It
opens it, updates it and closes it once everything is clean.

Renovate compares with the OSV database only for direct packages. That is why
the nightly check exists as well.

A merge to `master` is rolled out at once. So Jean merges, not a machine.

## When something is found

Tell Claude Code: "fix the vulnerabilities". The skill
`.claude/skills/deps-update` knows the way from the finding to a tested
change. What cannot be updated yet is written down in
[versions.md](versions.md).

## The way back

Is the image of the version before. It starts on a database with newer migrations than it
knows, so a migration only adds: new tables, new columns with a default. What takes something
away waits for a later version, when nobody wants to go back before the first one any more.

## From the Go backend

Until January 2027 the backend was written in Go. Tables, calls, cookies, settings and
the connection with idp are the same, so the change is a new image and nothing else:

- **The first start takes over** what the other one had done to the database (`take_over` in
  `backend/crates/server/src/db.rs`) and then applies what is new. From then on sqlx keeps
  its own list, `_sqlx_migrations`. The old one, `schema_migrations`, stays.
- **The way back is the last Go image:** `sha-9d06fac` for the app, `sha-46db701` for the
  runner, each on its own. It finds its list and its tables; what came since, it does not look
  at. Tried on 2027-01-02 with a copy of the real database.
- **The runner** changes by [a command of its own](deployment.md#the-runners-machine), before
  or after: the contract between the two is the same.
- `take_over` and the old table can go once nobody wants to go back.

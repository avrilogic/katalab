# Plan: Report a problem

How it works and why: [docu/reports.md](../../docu/reports.md).

## Constitution Check

| Principle | How |
|---|---|
| I, simple | No dependency. postgate-kit is not used: see *Complexity Tracking* |
| II, core | `internal/report`: rules, limits, delivery; ports `Inbox` and `Store`; adapters `postgate`, `pg`, `rpc` |
| III, contract | `ReportService` in `proto/`, not the multipart endpoint of postgate-kit, because plain HTTP is for probes, the web app and sign-in redirects only |
| IV, nothing trusted | Everything checked again in the core; no redirects, 15 seconds; key from the environment, in no error; no-fill in every field |
| V, tests | Rules in the core, the client against a real HTTP server, the stories in `tests/api/report.test.ts` and `tests/browser/report.test.ts` |

## Complexity Tracking

postgate-kit would save about 150 lines here. It lives in the registry of a
private Gitea, so the app image, the runner image, CI and the nightly audit
would all need its proxy and the internal certificate, and nobody else could
build KataLab. Its wire format and limits are followed.

## Tasks

- [X] T001 Contract, generated code, opening to guests
- [X] T002 Core with limits and delivery, its tests
- [X] T003 Client of postgate, store of the cursor, wiring, settings
- [X] T004 Dialog, screenshot, entries in header, foot, menu
- [X] T005 API and browser tests with a played postgate
- [X] T006 Documentation, draft for the privacy notice
- [X] T007 Key in production (2026-12-18), one test report (#8)
- [X] T008 Privacy notice, published on Jean's word (2026-12-18): reports are
  deleted at the latest one year after they are settled (postgate does it after 180 days)

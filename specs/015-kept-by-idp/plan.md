# Plan: Accounts that idp keeps

How it works: [docu/architecture.md](../../docu/architecture.md), *Who keeps an account* and *Connected by one line*. How to switch it on: [docu/deployment.md](../../docu/deployment.md).

## Design

The starter template has done this before, and its decisions K1 to K13 hold here (idp, `specs/003-accounts-from-services/template.md`). In short: linked and kept are two things (K1); who opens an account through idp is kept there from the start (K2); one form, and an address that is kept here is no business of idp's (K3); an address is unique among accounts kept here only (K4); name and address of kept ones come from the watch (K5); sessions hang on the one at idp or on the account (K6); moving is one transaction after the own password and a yes (K7), and so is the way back (K8); one form for the password (K9); admins are named (K10); `--for` (K11); `take-accounts-back` (K12); without a connection nothing of it exists (K13).

Where KataLab differs from it:

| | Here | Why |
|---|---|---|
| Links | the two columns of spec 014, one link for each account | they hold issuer and subject already, so nobody loses theirs. One provider is all there is |
| The port | one, `Line` | connection, watch and sign-in come from one kit, and nothing here is served by another combination |
| What the kit keeps | both texts in one table, sealed with `KATALAB_SECRET_KEY` | the connection holds a private key. Constitution, IV |
| Without the key, or without an https address | there is no line, and the card says what is missing | a key in the open would be worse than none |
| Who may open an account | `KATALAB_REGISTRATION`, as for everybody | there are no invitations |
| Proof before connecting, moving, deleting | the password, or a session younger than 15 minutes for whoever has none | there is no second step of our own to ask for |
| How signing in begins | the links `/auth/idp/start` as in spec 014, with `signup=1` for a new account | they work without a script |
| Connecting an account | the password first, then idp | the code by mail of spec 014 stays for the client by hand, which cannot be asked again who somebody is |

**Google stays, and follows the account.** A Google link of somebody whom idp keeps goes on working: they have chosen it, and it is their way in when they are locked out at idp. Its session follows the account at idp, but a second factor there is not asked for. By address Google finds, and makes, only accounts that are kept here.

**The client by hand and the line cannot be together.** Two connections to the same idp would mean two answers to "who has a say". A line in the environment beside the three settings of spec 014 is an error at the start.

## Dependencies

| What | Version (looked up 2026-12-26) | Why |
|---|---|---|
| `code.jeanavril.com/jean/idp-kit/go` | 0.6.0, not released yet; until then a `replace` | the connection, the watch over sessions, typing and moving. The same rules in every service, tested once |
| `github.com/coder/websocket`, `github.com/go-jose/go-jose/v4` | come with it | |

**Before the release**: idp-kit 0.6.0 is out, `backend/go.mod` requires it and has no `replace`. Until then neither CI nor the Dockerfile can build this branch.

## Constitution Check

| Principle | How |
|---|---|
| I, simple | One kit instead of code of our own; three columns, two small tables. No setting beside the line that is needed |
| II, core | `judge`, `confirm`, who may manage while idp is silent, what a kept account is: all in `internal/account`; the kit only in `internal/account/line` |
| III, contract | Calls and enums in `proto/katalab/v1/account.proto`; the redirects are plain HTTP |
| IV, nothing trusted | FR-001 to FR-007. Its one exception for secrets in the database, the keys of the tutor, gets a second one, see below |
| V, tests | Rules in the core, store against a real database, everything of the scenarios over HTTP against the kit's own test idp (`internal/server/idp_test.go`), the pages in `tests/browser/kept.test.ts` |

### Complexity Tracking

| What | Why it is needed | What was turned down |
|---|---|---|
| A second kind of secret in the database: the connection with idp, sealed as the tutor's keys are | A line that somebody pastes works once and is replaced by a key that the program makes itself; that has to be kept somewhere, and changes by itself | The environment: nobody can write into it while the service runs |
| An admin names an address that the service then calls, though the operator did not allow it beforehand | That is what connecting by a line is. It needs the admin's password anew, the line says how the other side proves itself, and idp-kit follows no redirects and has time limits | A list of allowed addresses as for the tutor: a second thing to set for what one line shall do. Who wants that sets `KATALAB_IDP`; then the page takes no line |

**Giving idp up** goes further than in the template: `take-accounts-back` also forgets the connection. Without that, accounts that are only connected would wait for an idp that is gone, and their sessions rest after a day.

## Threats

- **A stolen database**: the connection is sealed; without `KATALAB_SECRET_KEY` it says nothing. Ways in progress hold no password, and count for 15 minutes with a token that only the browser has.
- **Somebody at idp takes the address of somebody here**: addresses link nothing (FR-002). They get an account of their own, or none if the address is taken here.
- **Trying passwords**: the limits of the sign-in form come first and count for both places; idp counts for itself, too, by the real address of the browser.
- **An unlocked browser**: connecting, moving and deleting ask for the password, or a sign-in of the last 15 minutes. Going back asks at idp.

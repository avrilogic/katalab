# Plan: When Google does not speak for an address

How it works: [docu/architecture.md](../../docu/architecture.md), *Signing in*.

## Design

**A code, not a link.** The mails so far have links, which work in any browser.
Here that would be a trap: somebody begins with a Google account that has your
address, you click on the link in the mail, and their Google account is
connected with your account. So the mail has a code to type in, and it counts
only together with a random token in a cookie of the browser that began. The
mail can still be read on another device.

**No second table.** The code waits in `mail_links` like the links, with the
hash of token and code, so the database alone does not allow using it. Ten
characters are 50 bits, for one hour: nobody guesses that over the network, so
wrong codes are not counted.

**Undoing.** The notice needs a way to undo that also helps somebody who does
not trust their account any more, so it needs no session. It is a link
of the known kind. It changes nothing before a click on the page.

## Constitution Check

| Principle | How |
|---|---|
| I, simple | No dependency, no table; one column, two purposes of a link |
| II, core | The rule and both use cases are in `internal/account`; the adapter only passes `hd` on |
| III, contract | `ConfirmGoogle` and `DisconnectGoogle` in `proto/`; the redirect from Google stays plain HTTP |
| IV, nothing trusted | Both calls are public by decision (FR-005); the code field is no-fill |
| V, tests | Table test of the rule, store test, every scenario in `tests/api/register.test.ts` with a provider and mails of its own, the page in `tests/browser/learn.test.ts` |

## Tasks

- [X] T001 Rule with table test, `hd` from the ID token
- [X] T002 Column and purposes, store test
- [X] T003 Code, notice, undoing; contract and generated code
- [X] T004 Pages `/google` and `/google/undo`
- [X] T005 API and browser tests
- [X] T006 Documentation, draft for the privacy notice
- [X] T007 Privacy notice and roll-out, on Jean's word

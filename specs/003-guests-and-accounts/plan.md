# Implementation Plan: Guests and Accounts

**Branch**: `003-guests-and-accounts` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/003-guests-and-accounts/spec.md`

## Summary

A guest is an actor like a member, recognised by a cookie that comes with the
first run. The waiting line gets two classes and a forecast. `account` learns
registration, password links, Google and deletion. What guests type stays in
`localStorage` and is sent into the account after signing in.

## Technical Context

**Language/Version**: unchanged

**Primary Dependencies**: none new. SMTP and the OpenID Connect code flow are
written with the standard library; for tests `axllent/mailpit` in
`compose.yml` and a small OpenID server in the test itself.

**Storage**: `accounts.google_sub`, tables `mail_links`, `guests`, `guest_solved`

**Testing**: the line with plain tests and simulated time; the flows through the contract with real mails

## Constitution Check

| Principle | Result |
|---|---|
| I. Simple | no new service, no captcha, no token library |
| II. Core | the rules of the line stay in `Line`; mail and Google are ports of `account`. Guests are actors, so every store method keeps filtering by the actor |
| III. Contract | **Amended (1.2.0):** Google sends the browser back by a redirect, so `/auth/google/*` is plain HTTP |
| IV. Nothing trusted | every call is *public*, *open to guests* or *members only*; a new one is members only until somebody opens it |
| V. Real tests | real SMTP server, real redirects |

## Design

**Actor.** `kernel.Actor` gets `Guest`. The interceptor resolves the session;
without one, calls open to guests go on with the browser's guest, or with
nobody. Only a run makes a guest (and the cookie), so that looking around
leaves no trace.

**Line.** Members and guests wait separately. For every free place:

1. Guests may use it only while they hold fewer than capacity − reserve
   places (reserve: a quarter, at least one from two places on).
2. A member goes first, unless three members have already passed a waiting
   guest who may go.

The forecast plays this on: running jobs end when an average one of their
language would, then everybody who waits is placed by the same rules. It gives
place and time for all. The average follows the latest runs.

**Limits of guests:** 10 runs a minute per browser, 60 per network address
(IPv6: per /64), 50 waiting.

**Links in mails.** A random token, of which the database has only the hash,
with purpose and expiry. A registration waits in there with name and password
hash and becomes an account only when the link is used. The token is in the
address behind `#`, so no server writes it into a log.

**Same answer for everybody.** Registering and asking for a password always
send one mail, also to addresses that have, or do not have, an account; only
the text differs. So neither answer nor time tells anything. Three mails an
hour per address, ten per network address.

**Google.** Authorisation code flow with PKCE, state and nonce in a cookie for
ten minutes. The ID token comes straight from Google over TLS; issuer,
audience, expiry, nonce and `email_verified` are checked. Same confirmed
address means same account.

**Work of guests.** `Draft` stays as it is; for guests its remote end is
`localStorage`. After signing in, every entry is saved with version 0; if the
account has something else, the known question appears when the exercise is
opened. What the guest has solved is moved by the server.

**Operator.** `KATALAB_GUESTS`, `KATALAB_REGISTRATION`, mail and Google
settings, `KATALAB_LEGAL_DIR` with `imprint.md` and `privacy.md`.

## Project Structure

```text
backend/internal/account/            # + register.go, google.go, ports Mailer
backend/internal/account/{mail,google}/
backend/internal/run/line.go         # two classes, forecast
backend/internal/platform/site/      # what is switched on, legal texts
backend/internal/platform/db/migrations/0003_guests.sql
webui/src/routes/{register,confirm,password,imprint,privacy}/
legal/                               # drafts of the two texts
```

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| Plain HTTP for Google's redirect (principle III) | the browser arrives by a link, not by a call | a page that forwards the code by a Connect call would put it into the browser's history and scripts |

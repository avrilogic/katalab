# Feature Specification: When Google does not speak for an address

**Feature Branch**: `claude/google-link-proof-1af6b2`

**Created**: 2026-12-24

**Status**: Built

**Input**: Jean, 2026-12-24, about linking a Google account by the e-mail address: the comfort of today is fine, a better way is welcome. Changes User Story 4 of [spec 003](../003-guests-and-accounts/spec.md).

## Why

Until now, `email_verified` in Google's answer was enough to sign somebody in
to the account with that address. Google itself
[limits what it says](https://developers.google.com/identity/gsi/web/guides/verify-google-id-token):
it knows who owns an address **today** only if it hosts the address, which is
the case for `@gmail.com`, or if `email_verified` is set together with `hd`,
the domain of a Google Workspace. For a Google account that was made with any
other address, Google checked the address once. The mailbox may belong to
somebody else by now, for example after leaving a company or giving up a domain.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Google speaks for the address (Priority: P1)

Nothing changes, except that the owner of the account hears about it.

**Acceptance Scenarios**:

1. **Given** an address of Gmail or a Workspace and no account, **When** its owner signs in with Google, **Then** the account is made at once, without a mail.
2. **Given** an account with this address, **When** they sign in with Google, **Then** both are connected and they are signed in, and a mail tells the account so, with a link that undoes it.
3. **Given** that link, **When** it is used, **Then** Google is disconnected and every browser is signed out; password and work stay. It works once and for 30 days.

### User Story 2 - Google does not speak for it (Priority: P1)

One more step, once: a code by mail.

**Acceptance Scenarios**:

1. **Given** an account with this address, **When** somebody comes from Google, **Then** nothing is connected. They get a code by mail, and with it both are connected and they are signed in.
2. **Given** no account with this address, **When** somebody comes from Google, **Then** there is no account until they enter the code.
3. **Given** the right code, **When** it is entered in another browser than the one that began, **Then** it is refused.
4. **Given** a Google account that has been connected, **When** it comes again, **Then** it signs in without a code, whatever its address is by now.
5. **Given** an account that is connected with another Google account, **When** somebody enters the code, **Then** they are refused with the reason, as in User Story 1.

### User Story 3 - A stranger learns nothing (Priority: P1)

**Acceptance Scenarios**:

1. **Given** a Google account with an address it does not speak for, **When** it signs in, **Then** page and mail are the same whether there is an account, none, or one with another Google account.

### Edge Cases

- `email_verified` is false: refused as before; no mail goes out.
- `@googlemail.com`: Google's page does not name it, so it needs a code.
- No mail can be sent: the person is told, and nothing is connected. An installation without a mail server connects as in User Story 1 without a notice, and refuses in User Story 2.
- Too many mails: the limits of registering count here too (three an hour per address, ten per network address). The notice of User Story 1 is outside of them, or somebody could use them up to keep it away.

## Requirements *(mandatory)*

- **FR-001**: The rule when Google speaks for an address is one function of the core.
- **FR-002**: A connected account is found by Google's subject only, never by its address.
- **FR-003**: Until the code was entered, the answer MUST NOT depend on whether there is an account; the server does not even look.
- **FR-004**: The code MUST count only together with a secret in the browser that began.
- **FR-005**: `ConfirmGoogle` and `DisconnectGoogle` are open to everybody. **Decision**: who uses them has no session yet, or perhaps lost it to somebody else; each needs a secret instead.

## Success Criteria *(mandatory)*

- **SC-001**: A Google account with a foreign address cannot get into an existing account without its mailbox.
- **SC-002**: Who has Gmail, a Workspace or a connected account notices no further step.

## Later

- Connecting and disconnecting Google in the account settings.
- Entering the password instead of the code. It would show who has an account, unless everybody is asked for it.

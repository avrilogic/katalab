# Feature Specification: Accounts that idp keeps

**Feature Branch**: `idp`

**Created**: 2026-12-26

**Status**: Built, not rolled out

**Input**: Jean, 2026-12-26: KataLab is the first service whose accounts can be kept by idp (idp, specs 002 and 003, task T021): connected by one line, sessions that end here when they end there, accounts that move there with one click and back.

## Why

With [spec 014](../014-own-provider/spec.md) people sign in with idp, but idp has no say afterwards: a session here outlives the one there by weeks, and nobody can move. Now idp can be the place where an account lives, and KataLab is still a program that works without it.

Two things that must not be mixed up: an account is **connected** with somebody at idp, or idp **keeps** it. A connected account belongs here, with its password, name and address; idp is one more way in. A kept one has no password here, and is called what idp says.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Connect KataLab with one line (Priority: P1)

**Acceptance Scenarios**:

1. **Given** no connection, **When** an admin pastes the line that idp made under *Administration*, with their own password, **Then** KataLab is connected, and people see idp on the sign-in page.
2. **Given** only idp's address, **When** an admin enters it, **Then** KataLab shows a code, and is connected once an administrator of idp has approved it.
3. **Given** the line in `KATALAB_IDP`, **When** the service starts, **Then** it connects by itself, and the page only shows how it stands.
4. **Given** the client that was configured by hand (spec 014), **When** the line takes its place, **Then** everybody who had connected their account comes in as before, and nobody is signed out.
5. **Given** no line at all, **Then** nothing changes for anybody.

### User Story 2 - What ends there ends here (Priority: P1)

**Acceptance Scenarios**:

1. **Given** somebody who came from idp, **When** their session there ends, or their account is closed, removed or not allowed here any more, **Then** within two seconds their next call is refused and every open stream ends with the reason.
2. **Given** a session with a password of here, of an account that is connected, **When** idp closes the account, **Then** the same.
3. **Given** idp says nothing for 15 minutes, **Then** people learn on, but nobody whom idp has a say in manages anything, and a line on top says why. **After** 24 hours their sessions rest until idp is back. Whoever idp has no say in notices nothing.

### User Story 3 - One form for everybody (Priority: P1)

**Acceptance Scenarios**:

1. **Given** an address that is kept here, **When** its password is typed, right or wrong, **Then** idp never hears of it.
2. **Given** any other address, **When** idp allows that a password is typed here, **Then** it is checked there. Who needs more than a password goes on at idp, and comes back to where they wanted to go.
3. **Given** a wrong password, an address nobody has, an account that idp keeps, **Then** the words are the same.
4. **Given** somebody at idp who has no account here, **When** they come to sign in, **Then** they choose: a new account, or one that they have here already. **When** they came for a new account, **Then** it is there, and idp keeps it.

### User Story 4 - Move there, and back (Priority: P1)

**Acceptance Scenarios**:

1. **Given** an account that is kept here, **When** its owner enters the password and says yes at idp, **Then** idp keeps it: same account, same work, same password, which goes along as its hash. All other browsers are signed out.
2. **Given** they sign in at idp without saying yes, come back in another browser, or are somebody who has another account here, **Then** nothing has changed.
3. **Given** an account that idp keeps, **When** its owner proves at idp who they are and chooses a password for here, **Then** it is kept here again. If they leave in between, idp still keeps it.
4. **Given** an account that idp keeps, **When** its owner changes the password in the form as ever, **Then** it is changed at idp, or idp's own page is offered.

### User Story 5 - Without idp (Priority: P2)

**Acceptance Scenarios**:

1. **Given** idp is gone, **When** the operator runs `create-admin --for 24h`, **Then** there is an admin who can sign in and whose account ends by itself.
2. **Given** idp is given up, **When** the operator runs `take-accounts-back`, **Then** every account has a password of its own again, except those whose address somebody else here has.

### Edge Cases

- A guest's work follows into the account, whichever way they came in.
- Two accounts can have the same address, if idp keeps one of them. The address of somebody at idp opens nothing here.
- Google stays with an account that idp keeps. It opens it without idp being asked, but only while idp lets that account in.
- idp calls somebody by an address that does not fit here, or by none: they keep the one they had.

## Requirements *(mandatory)*

- **FR-001**: A session of somebody who came from idp begins only once idp has told KataLab itself of the sign-in.
- **FR-002**: A link says issuer and subject, one for each account. An address never links anything.
- **FR-003**: Connecting, moving and pasting a line need the password of the account anew; who has none needs a sign-in of the last 15 minutes.
- **FR-004**: Moving and going back count only with idp's word that the person said yes to exactly this, in the browser that began it, once, and for the session that began it.
- **FR-005**: The line and what idp-kit keeps lie sealed with `KATALAB_SECRET_KEY`. No log, answer or error text shows them.
- **FR-006**: KataLab names to idp who is an admin here, and how many accounts it keeps itself.
- **FR-007**: The answer to a wrong password does not tell who keeps an account, nor that there is one. The mail to its address may.

## Success Criteria *(mandatory)*

- **SC-001**: Whoever controls idp gets only into accounts that are connected with it or kept by it.
- **SC-002**: With idp switched off, whoever is kept here notices nothing.
- **SC-003**: Nobody loses their work or their account by moving, by going back, or by the change from the client of spec 014 to the line.

## Later

- Rights by roles of idp (its spec 004). KataLab knows one right, *admin*, and grants it itself.
- An address that people confirm at both places, for whom `take-accounts-back` leaves out.

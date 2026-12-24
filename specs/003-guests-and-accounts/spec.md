# Feature Specification: Guests and Accounts

**Feature Branch**: `003-guests-and-accounts`

**Created**: 2026-12-13

**Status**: Deployed (2026-12-13)

**Input**: User description: "Practising without an account is allowed. Two queues for running code: high priority for members, low priority for guests, with an estimate until the run. Accounts with e-mail registration and Google sign-in."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Start without an account (Priority: P1)

Somebody opens KataLab for the first time, clicks "Start" and solves an
exercise. Nobody asks who they are.

**Why this priority**: The whole point is a low threshold, and the first form is the highest one.

**Independent Test**: Open the start page in a fresh browser and solve `variables1` without signing in.

**Acceptance Scenarios**:

1. **Given** a visitor without an account, **When** they open any page of the courses, **Then** they see it like a member, without a detour over a sign-in page.
2. **Given** a guest, **When** they run code, **Then** it is checked exactly like a member's.
3. **Given** a guest who typed and solved something, **When** they come back with the same browser, **Then** code and progress are still there.
4. **Given** a guest, **When** they look at the page, **Then** it says, without getting in the way, that their work is only in this browser and that an account keeps it.
5. **Given** a guest who has solved an exercise, **When** they ask for the model solution, **Then** they get it; before that they do not.

---

### User Story 2 - Members first, guests not last forever (Priority: P1)

When places are scarce, members run before guests. Everybody who waits sees
how long it will probably take.

**Why this priority**: Opening the runner to everybody is only acceptable if it stays quick for those who are known.

**Independent Test**: Fill all places, let guests and members wait, and look at the order and the estimates.

**Acceptance Scenarios**:

1. **Given** guests who wait, **When** a member runs code, **Then** the member gets the next free place.
2. **Given** members who keep coming, **When** a guest waits, **Then** the guest gets a place after at most three members.
3. **Given** many guests, **When** they run code at once, **Then** they never take all places: at least a quarter, and at least one if there are two or more, is kept for members.
4. **Given** anybody who waits, **When** they look at the page, **Then** they see their place in the line and an estimate ("about 8 seconds"), which is corrected as the line moves.
5. **Given** a full line of guests, **When** another guest runs code, **Then** they are told to try again in a moment; members are not affected.
6. **Given** one network address that sends far more runs than a person, **When** it passes the limit for guests, **Then** further ones are refused, the limit is named, and an account is offered.

---

### User Story 3 - Register by e-mail (Priority: P1)

A guest wants to keep their progress, enters name, e-mail and password,
confirms the address and goes on where they were.

**Why this priority**: Without it only an admin can make accounts.

**Independent Test**: Solve two exercises as a guest, register, sign in on another device and find them solved.

**Acceptance Scenarios**:

1. **Given** a visitor, **When** they register, **Then** they get an e-mail with a link, and the account exists once the link was used.
2. **Given** an address that already has an account, **When** somebody registers with it, **Then** the page shows the same as always, and the e-mail says that there is already an account and how to get in.
3. **Given** a guest with code and solved exercises, **When** they have registered or signed in, **Then** their work moves into the account. If the account has other code for the same exercise, they are asked which to keep; what is solved on either side is solved.
4. **Given** somebody who forgot their password, **When** they ask for a new one, **Then** they get a link by e-mail that works once and for one hour, and all other sessions end.
5. **Given** a link that is too old or was used, **When** it is opened, **Then** the page says so and offers a new one.

---

### User Story 4 - Sign in with Google (Priority: P2)

One click instead of a password.

**Why this priority**: The most convenient way, but registration by e-mail works without it.

**Independent Test**: Sign in with a Google account that KataLab does not know, sign out, sign in again.

**Acceptance Scenarios**:

1. **Given** a Google account KataLab does not know, **When** its owner signs in, **Then** an account is made with the name and the address from Google, without a further e-mail.
2. **Given** an account with the same confirmed address, **When** the owner signs in with Google, **Then** it is the same account, and both ways work from then on. *Since [spec 013](../013-google-address/spec.md) this and scenario 1 hold as they are only for addresses Google speaks for; for others a code by mail comes first.*
3. **Given** a Google account whose address Google has not confirmed, **When** it is used, **Then** it is refused with the reason.
4. **Given** somebody who breaks off at Google, **When** they come back, **Then** they are on the sign-in page and nothing has happened.
5. **Given** a person with Google only, **When** they want a password too, **Then** they get one the same way as after forgetting it.

---

### User Story 5 - Leave again (Priority: P2)

A member deletes their account with everything in it, by themselves.

**Why this priority**: KataLab keeps names and addresses, so this belongs to it from the day strangers can register.

**Independent Test**: Delete an account and look for its data.

**Acceptance Scenarios**:

1. **Given** a member, **When** they delete their account and confirm it, **Then** account, code, progress and sessions are gone at once, and the address can register anew.
2. **Given** the last admin, **When** they try it, **Then** it is refused with the reason.
3. **Given** any page, **When** a visitor looks for it, **Then** privacy notice and legal notice are one click away.

### Edge Cases

- No e-mail can be sent at the moment: the visitor is told to try again later; nothing half-done stays.
- Somebody registers with the address of another person: without access to the mailbox no account is made, and the owner gets one e-mail, not a hundred.
- Cookies or the browser's storage are blocked: guests can still run code; the page says that nothing can be kept.
- Two guests share a network address (school, company): the limit per address is high enough for several people, and each browser has its own limit and its own run.
- A guest registers on a device where another person was signed in before: only the guest's own work moves.
- A guest signs in on a second browser with other guest work: it is merged there in the same way.
- Google sign-in is not set up: the button does not appear, everything else works.
- No runs so far: the estimate begins with two seconds per run.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Courses, exercises, hints and running code MUST be usable without an account. This replaces FR-005 of spec 001.
- **FR-002**: The work of a guest MUST stay in their browser. The server keeps no code and no progress of guests; it only recognises the browser, for limits and for what it has solved.
- **FR-003**: Solutions MUST only go to guests whose browser has solved the exercise, as judged by the server (spec 002, FR-010).
- **FR-004**: The order of runs MUST prefer members as described in User Story 2. One active run per person stays; for guests a person is a browser.
- **FR-005**: Limits for guests MUST be separate: per browser, per network address, and for the number waiting. Suggested: 10 runs a minute per browser, 60 per address, 50 waiting.
- **FR-006**: Everybody who waits MUST see place and estimate, updated at least every two seconds while it changes. The estimate follows from the latest runs, the places and the order.
- **FR-007**: An account MUST only come into being after the address was confirmed, by a link or by Google.
- **FR-008**: No page and no answer MUST reveal whether an address has an account.
- **FR-009**: Links in e-mails MUST work once, for a limited time (confirmation 24 hours, password 1 hour), and MUST be stored so that the database alone does not allow using them.
- **FR-010**: The number of e-mails per address and per network address MUST be limited.
- **FR-011**: Guest work MUST be taken over when registering or signing in, without silently overwriting anything.
- **FR-012**: The system MUST offer Google sign-in if the operator has set it up, and ask Google for nothing but name and address.
- **FR-013**: The operator MUST be able to switch off guests and registration separately, without a new version.
- **FR-014**: Members MUST be able to delete their account with all its data.
- **FR-015**: Privacy notice and legal notice MUST be reachable from every page. Their text comes from the operator.
- **FR-016**: Accounts made by an admin MUST keep working.

### Key Entities

- **Guest**: a browser without an account, recognised by a random token; what it has solved; forgotten after 30 days without a visit.
- **Account**: as before, plus the ways to sign in: password, Google, or both.
- **Pending registration / password link**: address, purpose, expiry; used once.
- **Line**: the waiting runs of members and guests, and the rule who is next.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A first-time visitor has run their first code within 30 seconds after opening the start page.
- **SC-002**: With guests filling the line, a member waits no longer than with one other member in front.
- **SC-003**: With members coming without a break, every guest runs after at most three members per place in the guests' line.
- **SC-004**: Half of the estimates are at most 30 % off, and 90 % are at most 5 seconds or 50 % off, whichever is more.
- **SC-005**: From "Register" to the confirmed account it takes under 2 minutes, most of it waiting for the e-mail.
- **SC-006**: In a test with 20 exercises of guest work, everything is in the account after registering.
- **SC-007**: After deleting an account, no table holds anything of it.

## Assumptions

- E-mails go out through the existing mailbox `no-reply@jeanavril.com`.
- For Google sign-in Jean creates the access in the Google console; it needs the public address of KataLab.
- The texts of privacy notice and legal notice need Jean's data and Jean's approval. A draft is part of this feature.
- E-mails are in English like the pages.
- Passwords follow the existing rule (at least 12 characters).
- No captcha at first. The limits and the priority protect the runner; if that is not enough, it is added.

### Before guests come from the internet

Jean accepted the runner's privileged container next to Gitea because only
Jean and friends use KataLab. Guests mean that **anybody** can run code there.
So the deployment has to choose: guests switched off, KataLab reachable only
for friends, or the runner on a virtual machine of its own. Jean chose the
virtual machine on 2026-12-13; spec 001 made it a matter of configuration.

### Later, not here

- Other providers than Google, two-factor sign-in, changing the address.
- Teams and classes, invitations.

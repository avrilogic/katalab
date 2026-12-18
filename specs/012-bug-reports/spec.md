# Feature Specification: Report a problem

**Feature Branch**: `010-system-design`

**Created**: 2026-12-18

**Status**: Built

**Input**: Jean, 2026-12-18: "KataLab still lacks the postgate interface, doesn't it? So that I can report bugs."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Say what is wrong, from where it is wrong (Priority: P1)

**Independent Test**: Open an exercise, report a problem, find it in postgate with the exercise and the last result.

**Acceptance Scenarios**:

1. **Given** any page, **When** somebody looks for a way to report, **Then** there is one in the header, at the foot of the page and in the menu of the account (on a phone: the last two).
2. **Given** the dialog, **When** it opens, **Then** it shows word for word what goes along (page, exercise, last result, browser), and one box switches all of it off.
3. **Given** a report, **When** a screenshot is wanted, **Then** the person adds one; none is ever taken by itself.
4. **Given** postgate does not answer, **When** somebody sends, **Then** they read so, nothing typed is lost, and a retry arrives once.
5. **Given** an installation without postgate, **When** a page opens, **Then** there is no way to report, and the call is refused.

### User Story 2 - Guests too (Priority: P1)

**Acceptance Scenarios**:

1. **Given** a guest, **When** they report, **Then** it arrives without an account and without a cookie; they may leave a contact.
2. **Given** a guest who has sent three reports in an hour, **When** they send another, **Then** it is refused and the limit is named.

### User Story 3 - An answer (Priority: P2)

**Acceptance Scenarios**:

1. **Given** a member who reported, **When** the operator answers in postgate, **Then** the member gets a mail with the answer and the number of the report.
2. **Given** a mail server that is out of order, **When** there is an answer, **Then** it is sent later, for up to a day.

## Requirements *(mandatory)*

- **FR-001**: The key of postgate stays on the server; the page talks to KataLab only.
- **FR-002**: Of a member, postgate gets the id of the account, neither name nor address. KataLab keeps no report.
- **FR-003**: `SubmitReport` is open to guests. **Decision**: who finds a bug should not need an account; Jean asked for bug reports. In return: 3 an hour per network address and 30 an hour for all guests together; members have 10 an hour.

## Success Criteria *(mandatory)*

- **SC-001**: The dialog passes the automatic check for accessibility in both modes at 1440 px and 360 px.

## Later

- A list of one's own reports in the account, with their state.
- Answers to guests by mail. Today the operator writes to the contact by hand.

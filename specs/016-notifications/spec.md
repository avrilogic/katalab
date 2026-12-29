# Feature Specification: Notifications

**Feature Branch**: `notifications`

**Created**: 2026-12-29

**Status**: Built

**Input**: The notifications and mails of the starter template for the services made from it, one after the other. Changes how [spec 012](../012-bug-reports/spec.md) brings answers.

## Why

KataLab sends few mails, as plain text, and whoever does not read them learns nothing: that
the password was changed is told nowhere, and an answer to a report is lost without a mail
server. People also cannot choose what comes.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Something happened to my account (Priority: P1)

1. **Given** an account, **When** its password is changed, or Google or idp is connected or disconnected, **Then** it stands at the bell and a mail comes at once, with what to do if it was somebody else.
2. **Given** somebody who got into an account, **When** they try to switch these mails off, **Then** they cannot.

### User Story 2 - My report was answered (Priority: P1)

1. **Given** a member who reported something, **When** the operator answers, **Then** the whole answer stands at the bell, and comes by mail as they have chosen: at once, once a day or never.
2. **Given** no mail server, **Then** the answer still stands at the bell.

### User Story 3 - I run KataLab (Priority: P2)

1. **Given** an admin, **When** 80 % of the tutor's month are used, **Then** they hear of it by mail and at the bell.
2. **When** somebody makes an account, **Then** it stands at the bell, without a name, and by mail only for who wants that.

### User Story 4 - Mails that are good to read (Priority: P2)

1. **Given** any mail of KataLab, **Then** it comes as text and as HTML in the colours of KataLab, light and dark, and loads nothing from anywhere.

### Edge Cases

- The mail server is away: news wait up to three days. Codes and links fail at once, as before, and the page says so.
- An account is deleted: its list, its choice and its name go with it.
- Guests have no bell.

## Requirements *(mandatory)*

- **FR-001**: What guards the account MUST always come by mail and at the bell.
- **FR-002**: A code, or a link that opens something, MUST NOT be stored, only its hash.
- **FR-003**: One event is one mail and one entry, also with several processes.
- **FR-004**: An entry is deleted after 90 days; the privacy notice says so.
- **FR-005**: No entry names another person.

## Success Criteria *(mandatory)*

- **SC-001**: Whoever does not read mails finds every answer in KataLab.
- **SC-002**: With no choice made, nobody gets more mails than before but for their own account.

## Later

- Push to a phone; practice reminders are not planned ([practice](../../docu/practice.md)).

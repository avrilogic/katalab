# Feature Specification: Administration in one place

**Feature Branch**: `007-admin-area`

**Created**: 2026-12-14

**Status**: Built

**Input**: User description: "Shall we put the platform settings into a dedicated admin area?"

Before this, *Accounts* and *Tutor* stood beside the courses in the navigation
of the learners, and the tutor had five tabs without addresses.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Everything an admin sets is in one place (Priority: P1)

**Independent Test**: Open *Admin* and reach every setting through its navigation.

**Acceptance Scenarios**:

1. **Given** an admin, **When** they open the app, **Then** the navigation has one entry for them, *Admin*, instead of one for each subject.
2. **Given** the administration, **When** a page is open, **Then** its navigation stands beside it and marks the page; on a phone it is a strip above it.
3. **Given** any page of the administration, **When** its address is copied and opened elsewhere, **Then** the same page opens.
4. **Given** the former addresses `/accounts` and `/tutor`, **When** they are opened, **Then** they lead to the new ones.

### User Story 2 - See what waits (Priority: P2)

**Independent Test**: Report an answer as a learner, then open the administration.

**Acceptance Scenarios**:

1. **Given** pictures or reports that wait, **When** an admin opens any page of the administration, **Then** the navigation shows how many.
2. **Given** the overview, **When** it opens, **Then** it shows the accounts, what the tutor has cost today, what waits, and what the operator has switched on in the configuration of the server.

### User Story 3 - Nobody else gets in (Priority: P1)

**Acceptance Scenarios**:

1. **Given** a member who is no admin, **When** they open an address of the administration, **Then** they read that it is for admins only, and the page asks the server for nothing.
2. **Given** a guest, **When** they open such an address, **Then** they are asked to sign in and come back to it.

## Requirements *(mandatory)*

- **FR-001**: The rights stay with the server: every call of the administration is refused to others, whatever the page shows.
- **FR-002**: The settings themselves, the contract and the database do not change.
- **FR-003**: What comes from the configuration of the server is shown, not edited.

## Success Criteria *(mandatory)*

- **SC-001**: Every page passes the automatic check for accessibility in both modes at 1440 px and 360 px, and none is wider than the window.

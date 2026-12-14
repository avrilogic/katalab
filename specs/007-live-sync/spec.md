# Feature Specification: Devices in step

**Feature Branch**: `007-live-sync`

**Created**: 2026-12-14

**Status**: Asked for by Jean (2026-12-14), built and live the same day

**Input**: User description: "I practised a bit on PC A, then on PC B, and the sessions are not in sync. Either streaming (one global event stream per user for any update, with automatic reconnect) or polling. With streams, notifications and the like are possible too."

## User Scenarios & Testing

### User Story 1 - Go on on another device (Priority: P1)

A member types on the laptop, walks to the desktop where the same exercise is
still open, and finds the code of the laptop there, without reloading.

**Acceptance Scenarios**:

1. **Given** the same exercise open on two devices, **When** one saves, **Then** the other shows that code within seconds, if nothing typed there waits to be saved.
2. **Given** both devices typed before either saved, **Then** the learner chooses one of the two versions, as before; nothing is overwritten silently.
3. **Given** an exercise opened earlier in the same tab, **When** it is opened again, **Then** it shows what was saved elsewhere in the meantime.

### User Story 2 - Progress everywhere (Priority: P1)

What is started or solved on one device is marked on the course pages and in
the belt of the others at once.

### User Story 3 - Gaps heal themselves (Priority: P1)

A laptop that slept, a lost connection, a restart of the service: the page
connects again by itself and reads again what it shows, so nothing missed in
the gap stays wrong.

### Later

The same stream carries other news to come: notifications, an answer of the
tutor on another device, a message of an admin. A page skips kinds it does
not know.

## Requirements

- **FR-001** One stream per open, visible page of a member: `LiveService.Watch`. Guests have one browser and no stream.
- **FR-002** Every saved change and every first success of a work is sent to every page of the account, the page that caused it included; never to another account.
- **FR-003** The stream starts with `ready`. From then on nothing is missed; after each `ready` the page reads its courses and open exercises again.
- **FR-004** A heartbeat every 25 seconds keeps proxies from closing the connection; 60 seconds without a word and the page connects again.
- **FR-005** The page connects again after 1 second, doubling up to 30, with jitter; at once when the browser is back online or the tab visible.
- **FR-006** A hidden tab lets go after 15 seconds, so that many tabs do not hold many connections; it reads again when it is visible.
- **FR-007** At most 16 streams per account. A page that cannot keep up (64 waiting events) is let go and comes again.
- **FR-008** A stream ends after 30 minutes and is opened again, so that an ended session is noticed.
- **FR-009** Stopping the service ends the streams at once instead of waiting for them.
- **FR-010** Nothing new is stored. The events hold what `GetExercise` returns anyway.

## Success Criteria

- **SC-001** Code saved on one device shows on the other within 3 seconds (browser test: two contexts of one account).
- **SC-002** No silent loss: typing on both sides still ends in the choice between two versions (browser test).

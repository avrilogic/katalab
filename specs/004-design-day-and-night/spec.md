# Feature Specification: Design by Day and by Night

**Feature Branch**: `004-design-day-and-night`

**Created**: 2026-12-13

**Status**: Built, waiting for Jean's look (SC-001)

**Input**: User description: "A more unusual design, not held back by the look of the component library. Elegant, along the lines of Windows Vista and Windows 11; not everything straight, curves where they do not disturb. A page people like to look at and like to spend time on. Design E is the light mode, design D the dark mode."

The drafts Jean chose on 2026-12-13:
[KataLab Design-Konzepte, round 2](https://claude.ai/artifact/TAxunjKnqKjFsLzsjd7D2m#page-runde2),
boards D and E. They show the direction; where this text says something else, this text counts.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A start page one likes to come back to (Priority: P1)

A learner opens KataLab and sees a calm page with one picture: a ribbon of
silk across the window. The ribbon is their course. The lessons lie on it as
points, and the one they are in is marked and named. One button leads on.

**Why this priority**: It is the first thing everybody sees, and it carries the new look.

**Independent Test**: Open the start page as a new visitor, with some progress, and with a finished course.

**Acceptance Scenarios**:

1. **Given** a learner who has begun, **When** they open the start page, **Then** the ribbon shows the lessons of the course they worked on last, with finished, current and untouched ones told apart, and the button continues where they left off.
2. **Given** a new visitor, **When** they open the start page, **Then** the ribbon shows the first course with nothing finished, and the button starts it.
3. **Given** the ribbon, **When** somebody points at a lesson or reaches it by keyboard, **Then** its name and progress appear, and choosing it opens the lesson.
4. **Given** the start page, **When** the learner looks below the ribbon, **Then** each course shows its progress and all its lessons by name, so nothing is only in the picture.

---

### User Story 2 - The same design by day and by night (Priority: P1)

KataLab follows the light or dark setting of the device. By day it is white
surfaces with round corners on a pale ground; by night dark petrol with
surfaces like frosted glass. It is recognisably the same page.

**Why this priority**: Jean's decision; people practise in the evening too.

**Independent Test**: Go through every page in both modes and switch while a page is open.

**Acceptance Scenarios**:

1. **Given** a first visit, **When** the page opens, **Then** it has the mode of the device from the first moment, without a flash of the other one.
2. **Given** any page, **When** somebody picks light, dark or "like the system", **Then** the whole page changes at once, the editor and the program output included, and the choice is kept in that browser.
3. **Given** an exercise with typed code, **When** the mode changes, **Then** code, cursor and result stay as they are.

---

### User Story 3 - A calm place to work (Priority: P1)

On the exercise page code, result and task are what one sees. The ribbon is
only a pale hint behind the surfaces.

**Why this priority**: People spend most of their time here. A beautiful page that disturbs reading would be a step back.

**Independent Test**: Solve ten exercises in both modes; compare with the page as it is today.

**Acceptance Scenarios**:

1. **Given** an open exercise, **When** the learner reads or types, **Then** nothing behind code or text moves or shines through it.
2. **Given** the new exercise page, **When** it is compared with the old one on the same window, **Then** the editor shows at least as many lines, and every action and shortcut of spec 002 is still there.
3. **Given** a message of the compiler, **When** it is shown, **Then** its colours and the marked lines can be read in both modes.

---

### User Story 4 - The belt (Priority: P2)

The ribbon is also a belt. Its colour tells how far one has come in the
course: white, yellow, orange, green, blue, brown, black.

**Why this priority**: It gives the name KataLab a meaning and a small reason to go on; the design works with one colour too.

**Independent Test**: Solve exercises across a limit and look at the ribbon.

**Acceptance Scenarios**:

1. **Given** a course, **When** the share of solved exercises passes a limit, **Then** the ribbon takes the next colour, and the page says so once, without a dialog.
2. **Given** any belt, **When** a learner looks at the page, **Then** the colour is named in words too.
3. **Given** a white belt by day or a black one by night, **When** the ribbon is shown, **Then** it stands out from the ground.

---

### User Story 5 - Every page belongs to it (Priority: P2)

Course overview, sign-in, registration, account, legal texts, dialogs and
messages have the same look.

**Why this priority**: One page in the old look breaks the impression, but the pages work until then.

**Independent Test**: Open every page and every dialog in both modes.

**Acceptance Scenarios**:

1. **Given** any page, dialog, menu or message, **When** it opens, **Then** it uses the surfaces, corners, type and colours of this design.

### Edge Cases

- The device asks for less motion: nothing moves, changes happen at once.
- The device asks for less transparency or more contrast, or cannot draw frosted glass: surfaces are opaque, everything stays readable.
- A narrow phone: the ribbon shows the part around the current lesson; the list below has all of them.
- A course with many more lessons than today: the points never overlap; if there is no room, the ribbon is wider than the window and starts at the current lesson.
- A finished course: the ribbon is black, every point is filled, and the button offers the other course.
- Somebody has chosen one of the old themes: they get the new design in the brightness they had.
- The browser's storage is blocked: the mode follows the device.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: There MUST be one design with a light and a dark mode. The six themes and the page that shows them are dropped; light, dark and "like the system" stay.
- **FR-002**: The start page MUST show the ribbon with the lessons of the current course, as in User Story 1.
- **FR-003**: Everything the ribbon says MUST also be there as text, and everything it offers MUST be reachable by keyboard.
- **FR-004**: Curves MUST appear only in the ribbon and in small pictures. Text, code, lists and fields stay straight.
- **FR-005**: The ribbon MUST NOT lie behind text without a surface in between, and no text on a translucent surface may lose its contrast whatever is behind it.
- **FR-006**: All text MUST have a contrast of at least 4.5 to 1 in both modes; marks and borders that carry a meaning at least 3 to 1. No meaning by colour alone.
- **FR-007**: The belt MUST follow from solved exercises of a course: white from the start, yellow from 10 %, orange 25 %, green 40 %, blue 55 %, brown 75 %, black at 100 %.
- **FR-008**: The exercise page MUST keep every function, shortcut and state of specs 002 and 003.
- **FR-009**: Nothing MUST move by itself for longer than a second. The ribbon stands still except when its colour changes.
- **FR-010**: Nothing of the design MUST be loaded from other servers.
- **FR-011**: The building blocks (surface, button, field, dialog, ribbon, small picture) MUST be described in one place in the documentation, so that spec 005 and later pages use the same ones.

### Key Entities

- **Mode**: light, dark or like the system; a setting of the browser, not of the account.
- **Belt**: derived from the progress of one course; nothing is stored.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Jean looks at the built start page and exercise page in both modes and says that this is the design to spend time with.
- **SC-002**: All pages pass an automatic check for contrast and keyboard use in both modes without a finding.
- **SC-003**: The start page is usable within 3 seconds on the first visit with 10 Mbit/s, the exercise page as fast as spec 002 (SC-006) asks.
- **SC-004**: Scrolling and typing stay smooth on an ordinary laptop without a graphics card, with the frosted glass switched on.
- **SC-005**: All tests of specs 002 and 003 pass.

## Assumptions

- The drafts differ in one point from this text: in draft D the ribbon is only a background. Here it carries the lessons in both modes.
- The limits of the belts are a suggestion and easy to change.
- Text stays in English.
- The component library stays underneath where it helps (menus, dialogs, keyboard use). What changes is how things look and how pages are laid out.

### Later, not here

- Streaks, points, badges (V2, spec 002).
- A logo of its own.

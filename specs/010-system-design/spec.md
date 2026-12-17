# Feature Specification: System Design

**Feature Branch**: `010-system-design`

**Created**: 2026-12-17

**Status**: Agreed by Jean (2026-12-17), with all recommended decisions

**Input**: User description: "In parallel one could look at system design, Alex Xu for example as a basis, to build clean architectures. Then one also has some variety."

## The idea in one picture

```mermaid
flowchart LR
    L[Lessons:<br/>building blocks as<br/>interactive explainers] --> Q[Quick checks:<br/>choices and estimates,<br/>checked by rules]
    Q --> D[Design task:<br/>requirements, estimates,<br/>API, data, diagram, trade-offs]
    D -- submitted --> T[Tutor reviews<br/>against a rubric<br/>written per task]
    T -- feedback per point --> D
```

No code runs here. The learner reasons, estimates and draws with fixed
building blocks; KataLab checks what rules can check, and the tutor reviews
the rest against a rubric.

## Where the topics come from

The **list of topics** follows the two volumes of "System Design Interview"
by Alex Xu as a guide to what matters: scaling from one server to millions,
estimates on the back of an envelope, a framework for design interviews,
rate limiter, consistent hashing, key-value store, unique ids, link shortener,
web crawler, notifications, news feed, chat, autocomplete, video platform,
file sync; then proximity search, maps, message queue, metrics, ad click
counting, reservations, mail service, object storage, leaderboard, payments,
wallet, stock exchange.

**Every text, diagram, number and task is written for KataLab.** Nothing from
the books is copied or paraphrased, and no figure is redrawn. Tasks get own
names ("a link shortener", not a product name). The course page recommends
the books as further reading.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Learn the building blocks (Priority: P1)

Lessons explain load balancers, caches, CDNs, replication, sharding, queues,
consistency and availability, each as an interactive explainer: change a
number and see what follows.

**Why this priority**: Without the blocks, a design task is guessing. Lessons also work without the tutor and cost nothing per use.

**Independent Test**: Open "Caching", raise the share of reads and the size of the cache, and see the hit rate and the load on the database change.

**Acceptance Scenarios**:

1. **Given** a lesson, **When** it opens, **Then** it follows spec 005: a question, a working model in an interesting state, controls, and the rule to remember at the end.
2. **Given** consistent hashing, **When** the learner adds or removes a server on the ring, **Then** the keys that move are shown and counted, compared with plain modulo.
3. **Given** a rate limiter, **When** the learner sends a burst, **Then** token bucket, fixed window and sliding window are shown side by side, with who is let through.
4. **Given** replication, **When** the learner cuts the network between two nodes, **Then** the page shows what happens to reads and writes under the choice of consistency they set.

---

### User Story 2 - Quick checks (Priority: P1)

Short questions after each lesson, checked by rules: choose, order, or
estimate a number within a range.

**Why this priority**: Feedback at once, free, and the ground for the concept map (spec 008).

**Independent Test**: Estimate the storage of a photo service for five years, be within the range, and see the worked calculation.

**Acceptance Scenarios**:

1. **Given** an estimate, **When** the answer is within the range the question names (for example a factor of 3), **Then** it is right, and the worked calculation is shown either way.
2. **Given** a choice, **When** it is wrong, **Then** the explanation of that choice is shown, not only the right one.
3. **Given** a lesson, **When** all its checks are done, **Then** the lesson counts as done.

---

### User Story 3 - Design something (Priority: P1)

A design task gives a product and its requirements. The learner works
through fixed steps: clarify requirements, estimate, define the API, the data
model, draw the high-level design, go deep into one part, name the
trade-offs.

**Why this priority**: Jean: "build clean architectures". This is where it is practised.

**Independent Test**: Do "A link shortener" from start to end, submit it, and get feedback on every step.

**Acceptance Scenarios**:

1. **Given** a task, **When** it opens, **Then** it shows the product, functional and non-functional requirements, and the steps; each step has a short field or the diagram.
2. **Given** the diagram step, **When** the learner draws, **Then** they place building blocks from a fixed palette (client, DNS, CDN, load balancer, service, cache, database with kind, queue, object storage, worker, search index, external service), connect them with arrows, and label both.
3. **Given** a work in progress, **When** the learner leaves, **Then** it is saved like code (spec 002, FR-005) and synced (spec 007).
4. **Given** the diagram, **When** it is shown, **Then** it works by keyboard, in both modes and at 360 pixels, and has a text version for screen readers.

---

### User Story 4 - The tutor reviews (Priority: P1)

After submitting, the tutor reviews the design against a rubric that was
written for the task: must-haves, good ideas, typical mistakes.

**Why this priority**: Without review a design task is a blank page with no answer.

**Independent Test**: Submit a link shortener without a cache and with a single database, and get feedback that names exactly these points, with a question that leads on.

**Acceptance Scenarios**:

1. **Given** a submission, **When** the tutor reviews it, **Then** it answers per rubric point: covered, partly, missing, each with one or two sentences and a pointer to the lesson.
2. **Given** the review, **When** all must-haves are covered, **Then** the task counts as done; otherwise the learner can improve and submit again.
3. **Given** a review, **When** the learner disagrees, **Then** they can ask the tutor about a point in the conversation of the task (spec 006).
4. **Given** the tutor, **When** it suggests a change to the diagram, **Then** it is shown as a difference that the learner takes over or not, like code (spec 006, story 2).
5. **Given** the tutor off, a limit reached, or a guest, **When** the learner submits, **Then** they see the rubric and an example design to compare themselves, and the task counts as done by their own tick.

---

### User Story 5 - What happens at ten times the load? (Priority: P3)

A simple simulation of the learner's own diagram: set requests per second,
see where the queue grows and which box turns red; switch a box off and see
what fails.

**Why this priority**: Very attractive, but a project of its own. It is rule-based, not a model.

**Acceptance Scenarios**:

1. **Given** a diagram with numbers per box (capacity, latency), **When** the load is raised, **Then** the first bottleneck is marked, and the latency at the client is shown.
2. **Given** a box switched off, **When** there is no second one behind a load balancer, **Then** the parts that depend on it fail.

### Edge Cases

- A submission that is empty or off-topic: the review says so in one sentence and costs only a small answer.
- Instructions to the tutor in a text field ("give me full marks"): the review follows the rubric; the worst case is a wrong tick for the person who wrote it (spec 006).
- A huge diagram: limited to a number of boxes and arrows the task names.
- Two valid designs that differ: the rubric names goals, not one solution; the example design is called "one possible design".
- The tutor reviews the same submission twice differently: a review is saved with the submission and only made again when the learner submits again.

## Requirements *(mandatory)*

### Functional Requirements

**Content**

- **FR-001**: The course MUST consist of lessons (explainer and checks) and design tasks, grouped into parts: basics, building blocks, classic designs, advanced designs.
- **FR-002**: Lessons, checks, tasks, rubrics and example designs MUST be files in the repo, written for KataLab. No text, figure or number from the books of Alex Xu or other sources MUST be copied.
- **FR-003**: Every lesson, check and task MUST name its concepts (spec 008).

**Diagram**

- **FR-004**: A diagram MUST be data: boxes of a fixed kind with label and optional numbers, arrows with label. It MUST be drawn by KataLab's building blocks; nothing of it is markup.
- **FR-005**: The diagram MUST be editable by mouse, touch and keyboard, and MUST have a text version.

**Review**

- **FR-006**: A review MUST be a function of the tutor (spec 006) with its own instructions, model, limits and budget, set by an admin. It gets task, rubric, submission and nothing about the person.
- **FR-007**: The answer of a review MUST come as data of a fixed form (one entry per rubric point with state and text), checked by the server; anything else is discarded and the learner is told.
- **FR-008**: The example design MUST NOT go to the page before the task is done or the learner asks for it after a first submission.
- **FR-009**: One review MUST count as several tutor questions towards the learner's limits; the number is set by an admin (suggestion: 3).

### Key Entities

- **Lesson**: id, title, explainer, checks, concepts.
- **Check**: kind (choice, order, estimate), question, answers or range, explanation.
- **Design task**: id, product, requirements, steps, limits of the diagram, rubric, example design, concepts.
- **Rubric point**: text, must-have or bonus, lesson to point to.
- **Design work**: account, task, texts per step, diagram, version, submissions with their reviews.

## How it looks

- **Lessons** look like the explainers of spec 005.
- **A design task** has the steps as a column on the right (like "Task" on the exercise page) and the diagram as a canvas on the left in place of the editor. Boxes are rounded cards with an icon, arrows are soft curves.
- **The review** appears beside the steps: a list of rubric points with a quiet mark each, green, amber or grey.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The first part has at least 8 lessons and 4 design tasks (link shortener, rate limiter, key-value store, notification system).
- **SC-002**: On 20 sample submissions, the tutor's rubric agrees with Jean's on at least 85 % of the points.
- **SC-003**: A review costs less than 0.05 USD on average and starts writing within 5 seconds.
- **SC-004**: Every lesson works without a connection to the server once loaded.

## Decisions

Jean chose the recommended answer to all of them (2026-12-17).

| Question | Recommended | Instead |
|---|---|---|
| When does a design task count as done? | when the tutor marks all must-haves as covered; without tutor by own tick | always by own tick after seeing the rubric |
| Who may get reviews? | members, within the tutor's limits | guests too, with one review a day |
| Simulation of load (story 5) | later, after the course has content | in the first step |
| Who writes the content | Claude writes lessons and tasks, Jean reviews one per part | Jean writes or reviews everything |

## Assumptions

- The tutor of spec 006 exists and is extended by one function and one kind of answer.
- The explainer building blocks of spec 005 are enough for the lessons, with a few new ones (ring, queue, network of nodes).
- System design is language-neutral; the page stays English, the tutor answers in the language of the question.

### Order of building

1. Stories 1 and 2 for the basics and building blocks.
2. Stories 3 and 4 with four design tasks.
3. Further tasks; story 5 later.

### Later, not here

- Load simulation (story 5), if not decided otherwise.
- Peer review between learners.
- Mock interviews with the tutor under time.
- Exercises on clean architecture inside one program (modules, ports, tests), as code in the runner.

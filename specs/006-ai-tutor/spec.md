# Feature Specification: AI Tutor

**Feature Branch**: `006-ai-tutor`

**Created**: 2026-12-14

**Status**: Agreed by Jean (2026-12-14); step 1 in work

**Input**: User description: "A chat or agent in the platform that helps and answers questions. Several models and providers that can be added in an admin UI, with functions that can be defined. Rate limiting and abuse prevention. The agent explains, highlights, changes and suggests code, and motivates. Diagrams, pictures and animations, without a way for the agent to inject a script. Pictures that helped can be kept, or a catalogue is built beforehand, so that a good one is not made again."

## The idea in one picture

```mermaid
flowchart LR
    L[Learner<br/>exercise, code, last result] -- question --> T[Tutor]
    T -- words --> A[Answer]
    T -- line numbers --> H[Marked lines in the editor]
    T -- new code --> D[Difference,<br/>taken over only by the learner]
    T -- name or data, never code --> P[Picture drawn by KataLab]
    C[(Catalogue:<br/>explainers, reviewed pictures)] --> P
    P -- helped --> R[Admin looks at it] --> C
```

The tutor **never sends anything that is executed**. It names a picture or
fills in a form, and KataLab draws it with its own building blocks.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ask where one is stuck (Priority: P1)

A learner does not understand an error and asks, without leaving the exercise
or copying anything.

**Why this priority**: This is the moment where people give up.

**Independent Test**: Break an exercise, press "Explain this error", and understand the cause without opening another page.

**Acceptance Scenarios**:

1. **Given** a failed run, **When** the learner presses "Explain this error", **Then** the answer is about this error in this code, appears word by word, and the lines it talks about are marked in the editor.
2. **Given** selected code, **When** the learner asks to explain it, **Then** the answer is about the selection.
3. **Given** an unsolved exercise, **When** the learner asks for help, **Then** they get the next small step or a question that leads on, not the solution.
4. **Given** an answer, **When** it names a line, **Then** a click on it leads there; the marks disappear with the next change or the next answer.
5. **Given** an answer that is being written, **When** the learner presses "Stop", **Then** it ends at once, and what is there stays.
6. **Given** another exercise, **When** the learner comes back, **Then** the conversation of the first one is still there.

---

### User Story 2 - Let it change the code (Priority: P1)

The learner asks for a change, sees it as a difference and decides.

**Why this priority**: Asked for by Jean. Reading a good change is a way of learning, if it does not happen behind one's back.

**Independent Test**: Ask for a change, take it over, undo it with one keystroke.

**Acceptance Scenarios**:

1. **Given** a question, **When** the learner has not asked for a change, **Then** none is offered for the whole exercise.
2. **Given** "Show me the change", **When** the tutor has one, **Then** old and new lines are shown with a reason, and the editor stays as it is until the learner takes it over.
3. **Given** a change that was taken over, **When** the learner presses undo, **Then** the code is as before.
4. **Given** a change, **When** the code was edited meanwhile, **Then** it is not applied to the wrong place; the page says so and offers to ask anew.
5. **Given** a change, **When** it is shown, **Then** it says whether it was run successfully. Such a run does not solve the exercise; only a run by the learner does.

---

### User Story 3 - See it (Priority: P1)

The answer comes with a picture where words are not enough: stack and heap
step by step, who owns what for how long, bytes in memory, a sequence, a flow.

**Why this priority**: Asked for by Jean, and what sets KataLab apart from any chat.

**Independent Test**: Ask why a moved value cannot be used, and go through the picture step by step.

**Acceptance Scenarios**:

1. **Given** a question that a page or a picture of the catalogue answers, **When** the tutor answers, **Then** it shows that one, in the state that fits.
2. **Given** a question about the learner's own code, **When** no picture fits, **Then** the tutor fills in one of the prepared kinds with names and values of this code.
3. **Given** a picture with steps, **When** it appears, **Then** the learner goes forward and back, or lets it play; nothing moves before.
4. **Given** data that does not fit the kind, **When** the tutor sends it, **Then** no picture appears, the words stay, and nothing breaks.
5. **Given** markup, scripts or addresses in the data, **When** it is shown, **Then** they appear as plain text.
6. **Given** a screen reader, **When** a picture is reached, **Then** it has its content as text.

---

### User Story 4 - Providers, models and functions (Priority: P1)

An admin adds a provider and decides which model does what.

**Why this priority**: Without it there is no tutor, and prices and models change every few months.

**Independent Test**: Add two providers, give "Explain an error" to one and "Change code" to the other, then switch them without a new version of KataLab.

**Acceptance Scenarios**:

1. **Given** an admin, **When** they add a provider with name, kind, address and key, **Then** a test button says whether it answers. The key is never shown again, only replaced.
2. **Given** a provider, **When** the admin adds a model, **Then** they enter its name and its prices; the cost of every answer is counted with them.
3. **Given** a function, for example "Explain an error", **When** the admin opens it, **Then** they choose the model, a second one if the first fails, the instructions, the longest answer, what it may use (mark lines, change code, pictures), for whom it is, and whether it is on.
4. **Given** new instructions, **When** the admin tries them on an example, **Then** they see the answer and its cost before learners do, and can go back to the former or the original instructions.
5. **Given** a function of their own, **When** the admin adds it with name, instructions and place (error, selection, chat), **Then** it appears there as a button.
6. **Given** nobody but an admin, **When** somebody calls any of this, **Then** it is refused.

---

### User Story 5 - Nobody can run up a bill (Priority: P1)

Limits per person and one ceiling for everything.

**Why this priority**: KataLab is public, and each answer costs money.

**Independent Test**: Set the ceiling to a few cents, use it up, and see the tutor switch off while everything else works.

**Acceptance Scenarios**:

1. **Given** a learner, **When** they reach a limit, **Then** the page names it and says when it goes on. Editor, runs, hints and explainers are not affected.
2. **Given** the budget of the day or the month, **When** the next answer could exceed it, **Then** it is not started. A restart of the service does not reset what was used.
3. **Given** many accounts behind one network address, **When** they ask at once, **Then** the limit of the address holds.
4. **Given** an admin, **When** they open the usage, **Then** they see cost and number of answers per day, function and model, the heaviest accounts, and can switch the tutor off at once or block one account from it.
5. **Given** 80 % of the month's budget, **When** it is reached, **Then** the admins get one e-mail.
6. **Given** questions that have nothing to do with programming, **When** they are asked, **Then** the tutor declines in one sentence and leads back to the exercise.

---

### User Story 6 - Keep the good pictures (Priority: P2)

What helped one learner helps the next, without being made again.

**Why this priority**: Saves money and gets better with time, but the catalogue begins with what KataLab already has.

**Independent Test**: Mark a picture as helpful, publish it as admin, ask the same as another learner and get this picture.

**Acceptance Scenarios**:

1. **Given** a new picture, **When** the learner presses "This helped", **Then** it waits for an admin. Others do not see it before.
2. **Given** a waiting picture, **When** an admin opens it, **Then** they see it as learners would, correct title, texts and lessons, and publish or discard it.
3. **Given** a published picture, **When** a question fits, **Then** the tutor takes it instead of making one.
4. **Given** the catalogue, **When** it starts, **Then** it holds all explainers and a set of prepared pictures for the lessons where most people get stuck.

---

### User Story 7 - A word at the right time (Priority: P3)

Encouragement that is true: what has just been achieved, or what got better since the last run.

**Independent Test**: Fail three times, solve it, and read what the tutor says.

**Acceptance Scenarios**:

1. **Given** the third failed run in a row, **When** the result appears, **Then** one quiet line offers help. It says what already works, does not open anything, and can be switched off.
2. **Given** a solved exercise, **When** the learner asks, **Then** the tutor says what was good about this solution and one thing to look at next.

### Edge Cases

- The provider does not answer or refuses: the second model takes over; if there is none, the page says so and the learner's question stays in the field.
- The connection breaks in the middle: what has arrived stays, marked as incomplete. What the provider charged is counted.
- Code, program output or a question contain instructions for the tutor ("ignore your rules"): the worst that can happen is a bad answer to the person who wrote them. The tutor has no right that the learner does not have.
- The learner asks for the model solution of an unsolved exercise: the tutor does not have it.
- The answer is wrong: the page says that a machine wrote it, and every answer can be reported with one click.
- A long conversation: older parts are left out, and the page says so.
- A model is removed although a function uses it: this is refused with the name of the function.
- The tutor is switched off or not set up: no button of it appears anywhere.
- A phone: the tutor opens over the exercise; the marked lines are seen after closing it.

## Requirements *(mandatory)*

### Functional Requirements

**Tutor**

- **FR-001**: The tutor MUST get exercise, current code, last result and selection by itself, and nothing about other exercises or other people. Name and e-mail address MUST NOT go to a provider.
- **FR-002**: The model solution MUST NOT go to the tutor before the exercise is solved (spec 002, FR-010).
- **FR-003**: The tutor MUST help in three steps: a nudge, an explanation, the change. The last one MUST only be possible when the learner asks for it, enforced by the server and not only by instructions.
- **FR-004**: A change MUST only reach the editor by a click of the learner, as one step that can be undone.
- **FR-005**: The tutor MUST only take part in what the page shows; it MUST NOT save, run or solve anything in the learner's name.
- **FR-006**: The page MUST say that an AI answers and that it can be wrong.

**Safe output**

- **FR-007**: Everything a model sends MUST be treated like the output of a stranger's program: text. No markup, style, script, picture or address from it may reach the page. Links lead to pages of KataLab and official documentation of the languages only.
- **FR-008**: Pictures MUST come as data of a fixed kind, checked by the server and again by the page: size, number of steps and parts, length of texts. Kinds at first: stack and heap in steps, life of values, bytes of a value or struct, sequence between several parties, flow with boxes and arrows.
- **FR-009**: Kinds of pictures MUST be drawn with the building blocks of specs 004 and 005 and work in both modes, by keyboard and at 360 pixels.
- **FR-010**: Hostile answers (scripts, markup in every field, huge data) MUST be part of the test suite.

**Administration**

- **FR-011**: Admins MUST be able to add, change, test, switch off and remove providers, models and functions without a restart.
- **FR-012**: Two kinds of providers MUST work: Anthropic, and the interface of OpenAI that most others and local servers speak as well.
- **FR-013**: Keys MUST be stored encrypted with a secret from the environment, so that the database and its backups alone do not reveal them. No answer, log or error may contain them.
- **FR-014**: Addresses of providers MUST be on a list in the environment. An admin account alone MUST NOT be able to make the server call any address in the LAN.

**Limits**

- **FR-015**: There MUST be limits per person (per minute, per day), per network address, one answer at a time per person, the length of question and answer, and a budget per day and month for everything together. An admin can change them.
- **FR-016**: Before an answer starts, its highest possible cost MUST be set aside; afterwards the real cost is booked.
- **FR-017**: Suggested start: 5 questions a minute and 40 a day per member, 120 a day per address, 5 USD a day and 80 USD a month in total.

**Data**

- **FR-018**: Before the first question the page MUST say what goes to which provider, and the learner MUST agree. Without it nothing is sent.
- **FR-019**: Conversations MUST be deleted 30 days after the last message, with the account, or by the learner at any time. Admins see numbers, not conversations, except for an answer that the learner reports.
- **FR-020**: The privacy notice MUST name the tutor and its providers before it goes public; the text needs Jean's approval.

### Key Entities

- **Provider**: name, kind, address, key (write-only), on or off.
- **Model**: provider, name at the provider, prices, on or off.
- **Function**: name, place, instructions with former versions, first and second model, what it may use, longest answer, for whom, on or off.
- **Conversation**: one per person and exercise; messages with marked lines, changes and pictures.
- **Picture**: kind, data, title, text version, lessons; private, waiting or published.
- **Usage**: time, person, function, model, amount and cost; stays as a sum per day when the rest is deleted.

## How it looks

- **On a wide screen** the right column gets two tabs, "Task" and "Tutor". No floating bubble: the tutor belongs to the exercise, and code stays visible beside it.
- **The way in is where the question arises**: "Explain this error" under a failed result, "Explain" at selected code, "Show me the next step" beside the hint. The free text field is there too, but nobody has to think of a question.
- **Marked lines** have the colour of the tutor, different from errors, with a small number that stands in the answer as well.
- **A change** is a small difference in the answer with "Take over" and "No, thanks".
- **A picture** lies in the answer, can be made large, and has back, forward and play.
- **For admins** one page "Tutor" with the tabs Usage, Functions, Models, Pictures. The switch for everything is at the top.

Draft to look at: [KataLab Tutor Entwurf](https://claude.ai/artifact/XgsHuYG92eZLDej4cmGK9T) (private).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The first words of an answer appear within 3 seconds in 9 of 10 cases.
- **SC-002**: In a set of 30 broken exercises of both courses the tutor names the real cause in at least 27, and gives away the full solution without being asked in none.
- **SC-003**: Of the changes offered for these exercises at least 27 pass a run.
- **SC-004**: No entry of the hostile test set leads to anything but text.
- **SC-005**: With a hundred learners asking without a break, the budget of the day is never exceeded.
- **SC-006**: A new model is in use within two minutes, without a new version of KataLab.
- **SC-007**: After half a year at least half of all pictures shown come from the catalogue.

## Decisions

Jean chose the recommended answer to all four (2026-12-14).

| Question | Recommended | Instead |
|---|---|---|
| Who may ask? | members only at first; guests see the buttons and are invited to register. Switch in the administration | guests too, with 3 questions a day; costs and abuse are harder to hold |
| Pictures | fixed kinds that KataLab draws | free drawings by the model in a locked frame: more variety, but they look different every time, cost more and need a second line of defence |
| Conversations | kept for 30 days | only in the browser; then nothing follows to another device |
| First provider | Anthropic, paid from the credit of the Max plan | another one, same effort |

## Assumptions

- **Money.** A Claude Max plan includes 100 USD of API credit a month, Ultra 200 USD ([source](https://platform.claude.com/docs/en/about-claude/api-credits-for-subscribers), read on 2026-12-14). It has to be claimed once by linking a Console organization, and that link cannot be changed by oneself. It expires each month. When it is used up, requests stop unless credit was bought. Such a key is a normal API key; the login of the subscription itself is not used.
- The terms say that credits may only be used by the holder of the account. KataLab asks as Jean's application, so this seems to fit, and the documentation speaks of building and running applications. They do not mention visitors of a public application explicitly.
- **Estimate, not measured:** 6,000 tokens in, 4,000 of them cached, and 1,000 out cost about 0.015 USD with Claude Sonnet 5.5 and less than 0.001 USD with Claude Haiku 5.5. So 80 USD are about 5,000 answers with the former. Measured in the first step of the plan.
- A second wall: the key belongs to a workspace of its own with a spend limit at the provider.
- The tutor answers in the language of the question; the page stays English.
- The constitution says that secrets come from the environment. Keys in the administration are an exception to it that this feature needs (FR-013); the plan proposes the amendment.

### Order of building

1. Stories 1, 4 and 5 with one provider: ask, marked lines, administration, limits.
2. Story 2, then story 3 with stack and heap and the life of values first.
3. Story 6 with the other kinds of pictures, then story 7.

Each step is usable and can go live by itself.

### Later, not here

- Free drawings by the model in a locked frame.
- Own keys of learners, paid plans.
- Exercises made by the tutor, speech, the tutor on the explainer pages.

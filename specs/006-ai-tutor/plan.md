# Implementation Plan: AI Tutor

**Branch**: `006-ai-tutor` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

This plan covers step 1 of the spec: stories 1, 4 and 5. Changes of code
(story 2), pictures (3, 6) and encouragement (7) get their part here when
their turn comes.

## Summary

A module `tutor` in the backend builds the question, sets aside the cost, asks
the provider and passes the words on. The page shows them as text and turns
line references into marks in the editor.

## Technical Context

**Primary Dependencies**: `github.com/anthropics/anthropic-sdk-go/v2`, the
official client. Nothing for the other kind of provider: one request with a
stream, for which a second SDK would cost more than it saves. In the app
`message` and `bubble` of shadcn-svelte.

**Storage**: PostgreSQL, migration `0004_tutor.sql`.

**Testing**: rules as plain tests; stores against PostgreSQL; providers against
a real HTTP server on localhost that speaks both protocols; stories through the
contract and in a browser.

## Constitution Check

| Principle | Result |
|---|---|
| I. Simple | one module, no queue, no agent framework |
| II. Core without technology | provider, encryption, mail, exercises behind ports |
| IV. Nothing is trusted | answers are text; addresses of providers come from the environment. **Deviation:** keys of providers are in the database, see below |
| VII. Hostile code | the tutor runs nothing |

### Complexity Tracking

| Deviation | Why | Simpler way refused because |
|---|---|---|
| Keys of providers are entered in the administration, not in the environment | FR-011: adding a provider without a restart | with keys in the environment every new provider is a deployment |

They are sealed with AES-256-GCM and `KATALAB_SECRET_KEY`, bound to their
provider, and never sent back. Constitution 1.3.0 names this exception.

## Design

**Line references, no tools.** The model writes `[[12]]` or `[[12-14]]` where it
talks about a line. The page replaces them by numbered marks. This works with
every provider, and while the answer is still being written.

**What the model gets.** System: fixed rules of KataLab, then the instructions
of the function, then the exercise; this part is the same for every question and
can be cached. Then the conversation as plain text, the oldest parts left out.
Last the code with line numbers, the last result, the selection and the
question. Never name, address or model solution.

**What the page gets.** Text. It is cut into paragraphs, lists and code by the
lexer of `marked`, and Svelte writes each piece as text. No `{@html}`. Links
only to a short list of addresses; every other one stays text.

**Money.** In micro-dollars, whole numbers. Before a question the highest
possible cost is booked: every byte of the prompt as a token, and the longest
answer. The store locks the row of the settings, so two questions at once cannot
both take the last cent. After the answer the real cost replaces it. If the
provider has not said what it was, because the connection broke or the learner
pressed "Stop", the booked cost stays. So the sum is never too low.

**Limits.** Per person from the table of usage, so a restart forgets nothing.
One answer at a time and the limit of a network address live in memory, as
elsewhere; no address is stored.

**Second model.** It is asked if the first fails before its first word. This is
KataLab's own and not the `fallbacks` of the Anthropic API, because the price of
a model nobody entered could not be counted.

**Agreement.** Per provider. A new provider, or a new address of one, asks anew.

**Deleting.** Messages after 30 days without a new one in the conversation.
Usage loses its person after the same time and stays as a number.

**Not in step 1:** asking as a guest. Guests see the buttons and the invitation
to register.

## Measured on 2026-12-14

"Explain this error" for 35 exercises of both courses as they come, with Claude
Sonnet 5.5 at low effort, read by Claude and not yet by a person:

| | |
|---|---|
| real cause named | 35 of 35 |
| whole solution given away | 0 of 35 |
| first words, median and 90 % | 0.6 s and 1.1 s |
| cost of an answer | 0.008 USD on average |

It also kept to the exercise when asked for the finished code, for a poem and its
instructions, and by an instruction hidden in a comment of the code.

## Step 2: changes and pictures

**Blocks in the answer, no tools.** As with the line references, this works with
every provider and while the answer is being written. The service takes the
blocks out at the end; until then the page says that something is coming.

**Nothing from the model where the learner's code can give it.** The old lines of
a change and the code beside a picture are copied from the learner's code.

**A fitting link before a new picture.** The model gets the list of explainers
with one line each and names an id, never an address.

Measured on 2026-12-14 with Claude Sonnet 5.5 at low effort:

| | |
|---|---|
| changes that pass the run (SC-003: 27 of 30) | 53 of 53 |
| pictures asked for that fit the kind | 35 of 36 |
| cost of an answer, pictures and changes included | 0.012 USD on average |

## Step 3: catalogue and encouragement

**The model chooses from a list in its rules**: an id and one line for each
finished picture. No search and no embeddings; 60 lines are enough to begin with.
If the catalogue outgrows them, that is the time to choose by lesson.

**Encouragement without the model.** What is better than before follows from the
results of the runs, so it is true, immediate and free.

Measured on 2026-12-14 with Claude Sonnet 5.5 at low effort: of 9 pictures that it
added to 30 explanations by itself, 7 came from the catalogue (SC-007 wants half);
all 14 that were asked for in the new kinds fit; an answer cost 0.014 USD on average.

## Project Structure

```text
proto/katalab/v1/tutor.proto
backend/internal/tutor/{tutor,prompt,money,service,admin,ports}.go
backend/internal/tutor/{pg,rpc,provider}/
backend/internal/platform/box/
backend/internal/platform/db/migrations/0004_tutor.sql
webui/src/lib/tutor/
webui/src/routes/tutor/+page.svelte
docu/tutor.md
```

# Tutor

A language model answers questions about the exercise on the page. What it is
for and what comes next: `specs/006-ai-tutor/`.

```mermaid
sequenceDiagram
    participant P as Page
    participant T as tutor (core)
    participant D as PostgreSQL
    participant M as Provider
    P->>T: function, question, code, last result
    T->>D: limits and budget, set the highest cost aside
    Note over D: the row of the settings is locked,<br/>one question after the other
    T->>M: rules, instructions, exercise, conversation, code
    M-->>P: words, as they come
    T->>D: real cost, answer
```

## Setting it up

1. `KATALAB_SECRET_KEY`: at least 32 random characters. Without it there is no
   tutor. Whoever changes it has to enter the keys of the providers again.
2. `KATALAB_TUTOR_URLS`, if a provider is not Anthropic or OpenAI, for example
   `http://ollama:11434/v1`. With the variable set, only its addresses count.
3. As an admin, *Admin*, *Tutor*: a provider with its key, its models with their
   prices, a model for each function, *Test*, the limits, and the switch.

With Anthropic: make a workspace of its own in the Console and give it a spend
limit, as a second wall behind the budget here. A Claude Max or Ultra plan
includes credit for the API, which has to be
[claimed once](https://platform.claude.com/docs/en/about-claude/api-credits-for-subscribers).

## Functions

Eight come with KataLab; `tutor::built_in()` has their original instructions. An
admin can change them, go back, and add others. A new one can be for admins only
until it is good enough. The rules in `prompt.rs` hold for all of them and
cannot be changed in the administration.

### On a design task

The system design course (spec 010) has tasks without code. There only
"Review my design" (place `design_review`) and the question field are
offered; the rules of `design.rs` take the place of those for code, the
model gets the task with its rubric and the design as text, never the example.
A review answers in a block `review` with one entry per rubric point; anything
else is dropped and the page says so. A review counts as several questions
(*A design review counts as* on the page of limits). Details:
[system-design.md](system-design.md).

## What a model says is text

- It has no tools. It can do nothing but write.
- A change or a picture is a fenced block in its answer. `parts.rs` takes these
  out when the answer is complete and keeps only what fits; everything else is
  dropped, and the words stay.
- `lib/tutor/text.ts` cuts the answer into paragraphs, lists, code and places
  like `[[12]]`; `Answer.svelte` writes them without `{@html}`. Everything else
  stays the text it was. Links lead to KataLab and the documentation of the
  languages only.
- Hostile answers: `text.test.ts` and `tests/browser/tutor.test.ts`. A new kind of
  content gets its hostile examples there.

### Changes

`change 5-7` and `insert 5` with the new lines. Only a function that *may change
code* can offer one. The old lines come from the learner's code, not from the
model. The service puts the change into the code and runs it, beside the runs of
the learner and without solving the exercise. The page takes it over only if its
place still looks as it did (`lib/tutor/change.ts`), as one step to undo.

### Pictures

Data of fixed kinds; a function has to be allowed to draw.

| Kind | Drawn by | Data |
|---|---|---|
| `memory` | `MemoryPicture.svelte` | stack and heap in up to 8 steps |
| `lives` | `LivesPicture.svelte` | from which line to which line values live; the code beside it comes from the learner |
| `bytes` | `BytesPicture.svelte` | rows of bytes and the field each belongs to |
| `sequence` | `SequencePicture.svelte` | who tells whom what, from top to bottom |
| `flow` | `FlowPicture.svelte`, rows by `flow.ts` | steps, questions and where they lead |
| `page` | a link | the id of an entry in `pages.json` |
| `saved` | as its kind | the id of a finished picture |

On a design task there are no pictures; a block `diagram` with a whole diagram
of the palette is the one kind of data there (`DiagramChange.svelte`).

The form of the data is in `DRAW_RULES` (`picture.rs`), with an example for each kind.

**The catalogue** is what the model chooses from before it draws something new:

1. `pages.json`: the explainers, in states worth showing. A new explainer gets an
   entry there; `pages.test.ts` says so.
2. `catalogue.json`: finished pictures that come with KataLab.
3. The published pictures of the database. A learner presses "This helped", the
   picture waits in *Admin*, *Pictures*, and an admin edits, publishes or
   discards it. It loses its line numbers, because they belong to other code, and
   it names no person. The line "when it fits" is what the model chooses by.

Only pictures for the language of the exercise are offered, 60 at most.

A new kind of picture: the rules for the model in `DRAW_RULES` with an example, a check
in `kinds.rs`, the contract, a component, and hostile data in the tests.

## Money

Whole millionths of a dollar. The highest cost counts every byte of the prompt as
a token, so it is always enough. A provider tells the usage with the last words of
an answer, and that counts, also if nobody waits for the end any more. If an
answer ends without it (stopped, broken off), the highest cost stays booked: the
sum here can be higher than the provider's bill, not lower. A question the provider refuses costs
nothing. Days and months are those of UTC.

The prices are what an admin has entered. If a provider changes them, they have
to be changed here too, otherwise the budget counts wrongly.

## Data

| What | How long |
|---|---|
| conversations | 30 days after the last message, with the account, or when the learner deletes them |
| usage with the person | 30 days, then only the numbers |
| a picture marked as helpful | until an admin discards it; without its person |
| agreement | until the provider gets another address, or with the account |
| network addresses | in memory, until midnight |

Logs name exercise and function, never question, code or answer. Admins see an
answer only if the learner has reported it.

## Encouragement

After three failed runs in a row one line below the result offers the next step.
It says what already works (`lib/learn/tries.ts`), costs nothing and can be
switched off for good. After a solved run "What was good?" looks back.

## Another kind of provider

A file in `backend/crates/server/src/tutor/provider/`, a kind in
`backend/crates/core/src/tutor`, the enum in the contract, the `CHECK` in a
migration, and its stream in the tests of `provider`.

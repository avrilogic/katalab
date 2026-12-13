# Implementation Plan: Explainers

**Branch**: `005-explainers` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md)

## Summary

Static pages of the web app. The examples are files; a script runs them
through clang and rustc in a container and records what these say. The pages
show the record, never a text somebody typed by hand.

## Technical Context

**Primary Dependencies**: none new in the app. For recording: the image
`docker/explainers` (the sandbox's Rust and the clang of its Debian).

**Storage**: none; the state of a page is in its address.

**Testing**: the record against the tools (`--check`); texts against the
record as plain tests; the pages in a real browser.

## Constitution Check

| Principle | Result |
|---|---|
| I. Simple | no framework for content: an explainer is a Svelte page and one entry in a list |
| II, III | backend and contract are not touched |
| VII. Hostile code | only our own examples run, in a container without a network, on the developer's machine |

## Design

**Record.** `scripts/explainers.mjs` writes `recorded.json`: sizes and values
for six targets (from the macros and the intermediate code of clang, so no
Windows or Arduino is needed), machine code at three levels, messages of rustc.
`--check` compares. It runs by hand before a change of the examples and after
an update of Rust; CI has no Docker daemon for it.

**Texts follow the record.** Tests hold what an explanation claims against
the record, for example that the loop is gone at O2.

**Frame.** `Explainer.svelte` gives every page its question, its rule, the
lessons and the tools. `Choice.svelte` is the one control: a group of radio
buttons, so that arrow keys work. `state.ts` reads and writes the address.

**List.** `explainers.ts` has name, question, summary, rule and lessons. Start
page, overview, search, navigation and the exercise page read it.

## Project Structure

```text
docker/explainers/Dockerfile
scripts/explainers.mjs
webui/src/lib/explain/{examples/,recorded.json,explainers.ts,state.ts,highlight.ts,*.svelte}
webui/src/routes/explained/{+page,data-types/+page,optimizer/+page,lifetimes/+page}.svelte
docu/explainers.md
```

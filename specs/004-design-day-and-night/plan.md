# Implementation Plan: Design by Day and by Night

**Branch**: `004-design-day-and-night` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md)

## Summary

Only the web app changes. One set of colours with a light and a dark side
replaces the six themes. A `surface` is the one building block of every page;
the ribbon is an SVG whose colours are CSS variables, so mode and belt change
it without a script.

## Technical Context

**Language/Version**: unchanged

**Primary Dependencies**: `@fontsource-variable/figtree` replaces
`@fontsource-variable/inter`: the letters for computers without Segoe UI. Nothing else.

**Storage**: none. The belt is derived from the progress.

**Testing**: belts, ribbon and contrast as plain tests; the pages in a real
browser in both modes; `axe-core` there for contrast and names (a development
dependency, because checking this by hand for every page and mode is not done twice).

## Constitution Check

| Principle | Result |
|---|---|
| I. Simple | no animation library, no canvas; about 80 SVG paths |
| II, III, VII | backend and contract are not touched |
| IV. Nothing trusted | the no-fill test keeps covering every field |
| V. Real tests | browser tests in both modes |
| VI. Dependencies | newest versions looked up |

## Design

**Colours** (`webui/src/colours.css`, before `themes.css`). The variables of
the component library stay, so its components follow by themselves. New:
`--glass`, `--edge`, `--lift` for surfaces; `--silk-edge`, `--silk-mid`,
`--silk-core`, `--silk-dot` for the ribbon, chosen by `data-belt`.

**Surface** (`@utility surface` in `app.css`). White with a soft shadow by
day, translucent with a blurred ground by night. The glass is so dense that the
weakest text keeps 4.5 to 1 even over the brightest part of the ribbon; the
contrast test calculates this worst case. With `prefers-reduced-transparency`,
`prefers-contrast` or without `backdrop-filter` it is opaque. Code and output
always lie on opaque ground.

**Ribbon** (`lib/silk/`). `silk.ts` interpolates between two curves; every
step is one stroke, and its shade follows its place. `Silk.svelte` draws it as
a background, `Ribbon.svelte` with the lessons as links on it. The width of the
drawing is that of the window, but at least 40 px per lesson; a narrower
window scrolls and starts at the current one.

**Belt** (`lib/learn/belt.ts`). Solved and total give the belt. When a run
earns a new one, `Desk` keeps it, and the result says so.

**Exercise page.** Three opaque surfaces with the ribbon pale in the gaps. The
header shrinks there by what the gaps need.

**Old settings.** The key of `mode-watcher` for the mode stays; the one for
the theme is no longer read.

## Project Structure

```text
webui/src/colours.css, app.css
webui/src/lib/silk/{silk.ts,silk.test.ts,Silk.svelte,Ribbon.svelte}
webui/src/lib/learn/belt.ts
webui/src/lib/components/ModePicker.svelte   # was ThemePicker
docu/design.md
```

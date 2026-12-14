# Design

One design with a light and a dark side (spec 004). The idea: calm surfaces
with round corners, after Windows 11 by day and the glass of Windows Vista by
night, and one picture, a ribbon of silk. The ribbon is the course: its
lessons lie on it, and it has the colour of the learner's belt.

Curves belong to the ribbon and to small pictures. Text, code, lists and
fields stay straight.

## Building blocks

| What | Where | Use |
|---|---|---|
| Colours | `webui/src/colours.css` | the variables of the component library, plus `--code-*`, `--glass`, `--edge`, `--lift`, `--silk-*` |
| `surface` | `app.css` | what content lies on; white by day, frosted glass by night |
| `surface-solid` | `app.css` | the same, opaque: for code, output and long reading |
| Button, field, dialog, menu | `lib/components/ui` | from shadcn-svelte, changed here; the button of a page has `size="xl"` |
| `Ribbon` | `lib/silk/Ribbon.svelte` | the ribbon with links on it, on the start page |
| `Silk` | `lib/silk/Silk.svelte` | the ribbon as a background; pale behind the exercise page |
| `Band` | `lib/explain/Band.svelte` | a short ribbon that hangs down: the life of a value |
| `ModePicker` | `lib/components` | light, dark, like the system |

Rules:

- Nothing is written straight onto the ribbon; a surface or a small opaque
  label lies in between.
- The colour never says something alone: a belt has its name next to it, a
  solved lesson a tick.
- Nothing moves by itself. Colours change within 0.8 seconds, with
  `prefers-reduced-motion` at once.
- With `prefers-reduced-transparency` or `prefers-contrast`, or where the
  browser cannot blur, glass is opaque.

## The ribbon

`silk.ts` goes in 72 steps from one curve to another. Every step is a stroke
whose `--shade` says how near to the middle it lies, and CSS turns that into a
colour between `--silk-edge`, `--silk-mid` and `--silk-core`. So neither the
mode nor the belt needs a script: `data-belt` on any element picks the colours
for everything in it.

The points keep 42 px between each other. Where the window is too narrow, the
ribbon is wider than it and starts at the current lesson.

## Belts

`lib/learn/belt.ts` has the limits, as a share of the solved exercises of a
course: white 0, yellow 10 %, orange 25 %, green 40 %, blue 55 %, brown 75 %,
black 100 %. Nothing is stored. A new belt needs a line there and two blocks in
`colours.css`.

## Administration

Everything for admins lies under `/admin`, with a navigation of its own beside
the page. A new page gets a line in `lib/admin/pages.ts` and a folder in
`routes/admin`; what waits for an admin gets a number there. The server checks
the rights with every call; the pages only spare others the sight.

## Type

`Segoe UI` where it is installed, otherwise `Figtree`, which comes with the
app. Code: `Cascadia Code` or the computer's own. Ligatures are off, because
learners must see the characters they have to type.

## Checks

- `colours.test.ts`: every text has 4.5 to 1 on its ground, and on glass over
  the brightest and darkest part of every belt.
- `tests/browser/design.test.ts`: `axe-core` on every page in both modes, the
  ribbon by keyboard and at 360 px, and the height of the editor.

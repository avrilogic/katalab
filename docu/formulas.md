# Formulas

Texts of problems, lessons and explainers write formulas in LaTeX: `$O(n \log n)$`
in a line, `$$…$$` as a block of its own. KaTeX renders them before the app is
built, not in the page:

```mermaid
flowchart LR
    T["texts in backend/problems, backend/design<br/>and Formula in webui/src"] --> S[scripts/formulas.mjs<br/>KaTeX]
    S --> J[webui/src/lib/math/formulas.json<br/>HTML and MathML]
    J --> P["Markdown, Rich, Formula"]
```

```sh
node scripts/formulas.mjs           # after a change of a formula
node scripts/formulas.mjs --check   # a unit test does this too
```

The page loads the style sheet and fonts of KaTeX, but none of its code. The
MathML in the output is what a screen reader reads.

- Only what is in the list counts as a formula. Any other dollar stays a
  dollar, such as `$x` in a macro of Rust or in what a learner wrote.
- A formula stands on one line of the text. Code between backticks is left alone.
- In JSON a backslash is written twice; in the markup of Svelte a brace is
  `&#123;` or `&#125;`.
- Where a page shows one line of plain text, `Rich.svelte` sets the formulas in
  it; numbers that a page computes as a fraction go into `Fraction.svelte`.
- Summaries, questions and names stay without formulas: the search and the tab
  show them as plain text. So do the examples of the design tasks, which are
  written as a learner would type them.

## Why KaTeX

MathJax would do as well, but KaTeX is smaller, renders in Node without a
browser, and its output needs no script. Writing MathML alone needs no library
at all, but it looks different on every system and lacks a font on some. KaTeX
is a development dependency: the list is checked in, and the build takes only
the styles and fonts.

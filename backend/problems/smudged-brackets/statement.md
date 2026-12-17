A scanner read an old program listing, but smudged some of its round
brackets. A smudged sign is shown as `*`; it may have been `(`, `)` or
nothing at all, each smudge on its own. The programmer wants to know if
the line could have been balanced: every `(` closed by a later `)`, and
no `)` without an open `(` before it.

Write `could_balance`, which tells whether some reading of the smudges
makes `line` balanced. An empty line is balanced.

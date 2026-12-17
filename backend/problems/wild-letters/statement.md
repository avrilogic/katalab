A crossword helper app keeps a word list. When a solver is stuck, she
types what she has, with a dot for every square she cannot fill yet:
`c.n.l` asks for a five-letter word with c, n and l in those places. The
app only says whether such a word is on its list.

Write `pattern_hits`, which returns for every pattern 1 if some word of
`words` fits it and 0 if none does. A dot stands for exactly one letter,
so a word fits only if it has the same length as the pattern.

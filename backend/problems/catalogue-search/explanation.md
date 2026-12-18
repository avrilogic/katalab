Let ok(i, j) say whether the rest of the code from i matches the rest of
the pattern from j. If pattern[j + 1] is `*`, the starred character
either matches nothing, ok(i, j + 2), or matches code[i] and stays
available, ok(i + 1, j). Otherwise pattern[j] must match code[i], and
ok(i + 1, j + 1) decides. Fill the table from the ends backwards;
ok(n, m) is true.

$O(n \cdot m)$ time and memory. Trying the choices of every `*` without the
table can take exponential time, for example on many `a*` in a row.

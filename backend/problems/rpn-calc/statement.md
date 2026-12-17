An old pocket calculator has no brackets. You type the numbers first and
the operator after them: `3 4 +` is 7, and `5 1 2 + 4 * + 3 -` is
5 + (1 + 2) · 4 - 3 = 14.

Write `evaluate`, which computes such an input, given as its tokens.
Operators are `+`, `-`, `*` and `/`; division cuts towards zero, so
-7 / 2 is -3. The input is always complete and never divides by zero.

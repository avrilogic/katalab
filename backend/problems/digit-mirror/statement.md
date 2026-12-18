A ticket machine stores numbers as 32-bit signed integers. On April
Fools' Day a technician switches on a prank mode: every number is
printed with its decimal digits in reverse order, keeping its sign, so
9070 comes out as 709 and −345 as −543. If the reversed number no
longer fits into 32 bits, between $-2^{31}$ and $2^{31} - 1$, the machine
prints 0 instead.

Write `reverse_digits`, which returns what the machine prints for `x`.

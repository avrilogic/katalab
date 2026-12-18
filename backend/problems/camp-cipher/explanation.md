Let R(i) be the number of readings of the first i digits. The last sign
of such a reading is either the digit i alone (if it is not 0), which
leaves R(i - 1) readings before it, or the two digits i - 1 and i (if
they form a number from 10 to 32), which leaves R(i - 2).
So $R(i) = [\text{single}] \cdot R(i-1) + [\text{pair}] \cdot R(i-2)$, with R(0) = 1.

Only the last two values are needed: $O(n)$ time, $O(1)$ memory. Listing every
reading takes as long as there are readings, which grow exponentially.

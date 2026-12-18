Greedy (always the largest coin) fails: with 1, 3 and 4, it pays 6 as
4 + 1 + 1 instead of 3 + 3. Instead fill a table: fewest(a) is one more
than the smallest fewest(a - c) over all coins $c \le a$, with fewest(0) = 0.

$O(\text{amount} \cdot \text{coins})$ time, $O(\text{amount})$ memory.

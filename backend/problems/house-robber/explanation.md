For each house, the best total up to it either skips it (the best up to
the house before) or takes it (the best up to two houses before, plus
this one). best(i) = max(best(i - 1), best(i - 2) + cakes(i)).

Only the last two values are needed: $O(n)$ time, $O(1)$ memory.

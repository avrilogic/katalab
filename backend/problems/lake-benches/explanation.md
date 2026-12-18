On a straight row this is the classic choice per bench: skip it (keep the
best so far) or take it (the best up to two benches before, plus it).
The ring only adds that the first and the last bench exclude each other.
So one of them is left out: solve the row without the first bench and the
row without the last, and take the better. One bench alone is its own
answer.

Two passes: $O(n)$ time, $O(1)$ memory. Cutting the ring at every bench and
solving each row costs $O(n^2)$.

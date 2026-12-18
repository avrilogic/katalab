Let L(i, j) be the answer for the first i notes of one and the first j of
the other. If the last notes are equal, L(i, j) = L(i - 1, j - 1) + 1;
otherwise one of them is not part of the answer, so L(i, j) is the larger
of L(i - 1, j) and L(i, j - 1).

A table of (n + 1) × (m + 1): $O(n \cdot m)$ time; two rows are enough memory.

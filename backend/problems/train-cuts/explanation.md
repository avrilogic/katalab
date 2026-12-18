First note the last position of every letter. Then walk along the train:
a piece that contains a letter must reach at least to that letter's last
position, so keep the farthest such end of the current piece. When the
walk arrives at that end, nothing inside points beyond it: cut here.
Cutting as early as possible leaves the most room for later pieces.

Two passes: $O(n)$ time, and $O(1)$ memory besides the result (one entry per
letter). Checking every possible cut against the whole rest of the train
costs $O(n^2)$.

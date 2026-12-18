Walk the tree level by level with a queue, as in a breadth-first search,
and take the last node of every level. Equally good: a depth-first walk
that visits the right child before the left one and records a node when
it is the first one seen at its depth.

Every node is handled once: time $O(n)$, memory for the widest level (or
for the height with the depth-first walk). Following only right children
is the tempting mistake: it misses levels that only the left half
reaches.

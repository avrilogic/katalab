A layout with one way between any two of n tanks is a tree, and a tree
has exactly n - 1 edges. So first check the number of pipes. Then join
the tanks pipe by pipe with union-find: if a pipe connects two tanks that
are already connected, it closes a loop. With n - 1 pipes and no loop,
everything is connected.

Nearly $O(1)$ per pipe with path compression: $O(n + m)$ time, $O(n)$ memory.
A breadth-first search from tank 0 that must reach all n tanks, after
the count check, works as well.

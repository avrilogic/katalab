The two neighbours give two separate rules, so handle them in two passes.
Going left to right, a child with more points than the left neighbour
gets one more than that neighbour, otherwise 1. Going right to left, a
child with more points than the right neighbour needs at least one more
than that neighbour: raise it if needed. Each value is the least that
its rules allow, so the sum is the smallest total.

Two passes: $O(n)$ time, $O(n)$ memory. Starting everyone at 1 and fixing
one broken rule at a time, checking the row from the start after each
fix, costs $O(n^2)$.

The best banner has the height of the lowest stall it covers, and
reaches left and right until a lower stall stops it. Walk from left to
right with a stack of stall positions whose heights rise. When a stall
is lower than the top of the stack, the top can reach no further right:
pop it, and its banner spans from the stall below it on the stack to
the current one. A final stall of height 0 empties the stack at the end.

Every stall is pushed and popped once: $O(n)$ time, $O(n)$ memory. Trying
every pair of first and last stall, with the lowest in between, is
$O(n^2)$.

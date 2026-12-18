Look at a waypoint and the one after it. If the path still climbs there,
the summit lies to the right; if it descends, the summit is this point or
lies to the left. Keep the half that holds the summit until one point is
left.

The comparison only needs `heights[mid + 1]`, which always exists while
the range has two points or more. Time $O(\log n)$, extra memory $O(1)$.
Walking up the path until it turns costs $O(n)$.

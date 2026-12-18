The cost of a route is not a sum but its largest step, and it never
falls as the route grows, so Dijkstra still works. Keep a min-heap of
squares with the steepest ramp needed to get there. Pop the square with
the lowest value: that value is final. For each neighbour, push
max(value, difference of the two heights). The bottom right square's
value, once popped, is the answer.

$O(N \log N)$ for N squares, $O(N)$ memory. Binary search over the answer,
with a search "can we get through with ramps up to h?" per guess, costs
$O(N \log H)$ for heights up to H.

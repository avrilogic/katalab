At minute t the boat can use exactly the squares of height at most t, so
the answer is the smallest possible "highest square" of a path from
corner to corner, start and end included. Dijkstra finds it: the cost of
a path is not a sum but its maximum, which also never falls as the path
grows. Pop the square with the lowest cost from a min-heap; its cost is
final. Push each neighbour with max(cost, its height).

$O(N \log N)$ for N squares, $O(N)$ memory. Binary search over t with a
breadth-first search "can the boat cross at t?" for each guess takes
$O(N \log H)$ for heights up to H, and is just as good.

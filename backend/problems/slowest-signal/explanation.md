Each box hears the alarm at the length of the shortest path from the
start: Dijkstra's algorithm. Keep a priority queue of (time, box), pop
the earliest, and if the box has no time yet, give it this one and push
its neighbours with the time plus the wire.

With a binary heap: $O((V + E) \log V)$. The answer is the largest time,
or -1 if a box has none.

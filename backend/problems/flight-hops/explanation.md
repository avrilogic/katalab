Dijkstra alone ignores the number of flights. Instead relax all flights
stops + 1 times, like Bellman-Ford, but each round only from the prices
of the round before. After round i, every price uses at most i flights.

$O(\text{stops} \cdot \text{flights})$ time, $O(n)$ memory.

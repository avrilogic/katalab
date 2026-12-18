Compare squared distances, $x^2 + y^2$: they order the scooters like the
real distances, without roots or rounding, and make ties exact. Keep a
max-heap of the k best so far, ordered by (distance, number). Push each
scooter; when the heap holds more than k, pop its top, the worst of
them. At the end the heap holds the k picked scooters; sort their
numbers.

Time $O(n \log k)$, memory $O(k)$. Sorting all scooters costs $O(n \log n)$;
ranking each one by counting the scooters closer than it costs $O(n^2)$.

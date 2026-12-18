Two texts are rearrangements of each other when every letter occurs
equally often in both. Count the letters of the first into 26 counters,
subtract those of the second, and check that all counters are 0.

Time $O(n)$, memory $O(1)$ for the fixed alphabet. Sorting both texts and
comparing works too, in $O(n \log n)$.

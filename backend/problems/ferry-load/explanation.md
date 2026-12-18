For a given load limit, one pass tells how many days it needs: fill the
ferry crate by crate and start a new day when the next crate would not
fit. A larger limit never needs more days, so binary search on the limit
for the smallest one that needs at most `days` days. It lies between the
heaviest crate, which must fit, and the weight of all crates, one trip.

Each test costs $O(n)$, the search tries $O(\log(\text{sum}))$ limits: $O(n \log(\text{sum}))$
in all, $O(1)$ memory. Trying every limit upwards from the heaviest crate
costs $O(n \cdot \text{sum})$ in the worst case.

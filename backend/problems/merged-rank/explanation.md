The k fastest times are some i from `first` and k - i from `second`. The
right i is the smallest one with `first[i] ≥ second[k - i - 1]`: from there
on, taking more from `first` would only take slower times. As i grows,
`first[i]` grows and `second[k - i - 1]` shrinks, so binary search for it
between max(0, k - len(second)) and min(k, len(first)).

Place k is then the larger of `first[i - 1]` and `second[k - i - 1]`, the
last time taken from each list. Time $O(\log \min(m, k))$, memory $O(1)$.
Merging the lists up to place k costs $O(k)$.

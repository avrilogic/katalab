Let `P[j]` be the sum of the first `j` changes. The stretch from `i` to
`j - 1` climbs `P[j] - P[i]`, so it counts when `P[i] = P[j] - gain`.
Walk once, keep in a hash map how often each prefix sum occurred so far
(start with 0 once), and add the count of `P[j] - gain` at every step.

Time $O(n)$, memory $O(n)$. Changes may be negative, so a sliding window
does not work: a sum can fall again. Trying every start and end is
$O(n^2)$.

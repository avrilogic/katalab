Put all numbers into a hash set. A number `x` starts a run only if
`x - 1` is not in the set; from each start, count up `x + 1`, `x + 2`,
... while they are in the set.

Every number is counted once from its run's start, so the walks cost $O(n)$
together, and the set $O(n)$ memory. Sorting first also works in
$O(n \log n)$. Counting up from every number with a search through the
whole list is $O(n^2)$ or worse.

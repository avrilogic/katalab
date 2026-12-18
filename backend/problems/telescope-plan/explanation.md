Sort the observations by start. If two of them overlap, then so do two
that are neighbours in this order: an observation clashes with a later
one only if it also clashes with the one right after it, which starts
no later. So it is enough to check that each one ends no later than the
next one starts.

Sorting costs $O(n \log n)$, the check $O(n)$. Comparing every pair is
$O(n^2)$: five billion pairs for 100,000 observations.

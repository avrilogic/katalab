Let up(s) be the length of the longest trail that starts at square s: 1
plus the largest up() of its higher neighbours. Since every step goes
uphill, these definitions never run in a circle, so each up(s) can be
computed once and kept: with a memoised depth-first search, or, without
recursion, by handling the squares from the highest to the lowest, so
that the higher neighbours are always done. The answer is the largest
up(s).

Sorting the squares costs O(r·c · log(r·c)); the rest is O(r·c), with
O(r·c) memory. Searching every trail from every square without keeping
results is exponential.

Let ok(i) say whether the first i letters can be cut into words. ok(0) is
true, and ok(i) is true if some word of the list ends at letter i and
ok(i - its length) is true. Put the words into a hash set; for each end,
only starts at most the longest word back need to be tried.

With n letters and words of at most L letters: $O(n \cdot L)$ look-ups of
strings of length up to L, $O(n)$ memory. Trying every cut without the
table can take exponential time on tapes like "aaaa…ab".

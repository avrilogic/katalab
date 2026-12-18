Let ok(i, j) say whether the first i letters of the first message and the
first j of the second make up the first i + j letters heard. The last of
those heard letters came either from the first message (it equals
first[i − 1] and ok(i − 1, j) holds) or from the second (it equals
second[j − 1] and ok(i, j − 1) holds). ok(0, 0) is true.

A table of (n + 1) × (m + 1): $O(n \cdot m)$ time; one row of it is enough
memory. Following both choices at every letter without the table can
take exponential time when the messages share long runs of one letter.

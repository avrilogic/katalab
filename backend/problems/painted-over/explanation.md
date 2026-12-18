Let W(i, j) be the number of ways to keep the first j letters of the word
from the first i letters of the banner. Letter i of the banner is either
painted over, W(i − 1, j), or, if it equals letter j of the word, kept as
that letter, W(i − 1, j − 1). W(i, 0) = 1 and W(0, j) = 0 for j > 0.

$O(n \cdot m)$ time. One row is enough memory if j runs from the end of the
word to the start, so that W(i − 1, j − 1) is still the old value.
Choosing which letters to keep one by one is exponential.

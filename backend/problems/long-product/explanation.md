Do what you do on paper, but collect the column sums in an array. The
product has at most `len(a) + len(b)` digits. Digit `i` of `a` times
digit `j` of `b` lands in position `i + j + 1` of that array, counted
from the left; add it there, keep the last digit and carry the rest one
position to the left. Finally drop the leading zeros, and return "0" if
nothing is left.

Time $O(n \cdot m)$ for n and m digits, memory $O(n + m)$. Adding up shifted
copies of `a` as texts does the same work with more copying.

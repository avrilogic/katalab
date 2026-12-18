Let D(i, j) be the distance between the first i characters of one and the
first j of the other. If the last characters match, D(i, j) =
D(i - 1, j - 1). Otherwise it is 1 plus the smallest of D(i - 1, j)
(delete), D(i, j - 1) (insert) and D(i - 1, j - 1) (replace). D(i, 0) = i
and D(0, j) = j.

$O(n \cdot m)$ time; one row of the table and one remembered value suffice.

Sort the charges. Fix the smallest charge `a` of the trio, then look for
two more right of it with two pointers, one from each end: if the three
add up to less than 0, move the left pointer up; if more, the right one
down; if exactly 0, count the trio and move both. Skip charges equal to
the previous one at every place, so each set is counted once.

Sorting is $O(n \log n)$, the pointer walks $O(n)$ for each `a`: $O(n^2)$ time,
$O(1)$ memory besides the sort. Trying all triples is $O(n^3)$.

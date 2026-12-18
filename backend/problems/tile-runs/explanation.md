The smallest number left must start a run, since nothing smaller can
take it in. So count the tiles per number and go through the numbers in
increasing order: if k tiles of number v are left, k runs start at v,
and each of v + 1, …, v + w − 1 must have at least k tiles left, from
which k are taken. If one has fewer, the answer is no.

Sorting (or an ordered map) costs $O(n \log n)$; the runs take $O(n)$ in all.
Taking the smallest tile and searching every tile of its run in the
whole list costs $O(n^2/w)$.

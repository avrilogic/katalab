Keep a min-heap of the k largest values seen so far. Push each value; if
the heap grows beyond k, pop its smallest. At the end the smallest value
in the heap, its top, is the k-th largest overall.

Time $O(n \log k)$, extra memory $O(k)$. Sorting everything costs
$O(n \log n)$; quickselect is $O(n)$ on average but $O(n^2)$ in the worst case.

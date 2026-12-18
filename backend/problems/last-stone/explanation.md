The two heaviest must be found again after every push: a max-heap gives
them in $O(\log n)$. Pop two, push the difference if it is not zero, and
repeat until at most one block is left.

$O(n \log n)$ time. Sorting again after every push would cost $O(n^2 \log n)$.

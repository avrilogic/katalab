Count the jobs per filament and keep the counts in a max-heap. Work in
rounds of gap + 1 slots: in each round take up to gap + 1 different
filaments with the most jobs left, one job each, and put back those that
still have jobs. A full round costs gap + 1 slots, the last one only the
jobs it printed. Serving the filament with the most work first is what
keeps idle slots to a minimum.

Counting is $O(n)$; there are at most n rounds, and each moves at most 26
counts through a heap of at most 26: $O(n)$ in all. Trying orders by brute
force grows factorially. A formula gives the same: (largest count - 1) ×
(gap + 1) plus the number of filaments with the largest count, but at
least n.

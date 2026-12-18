Look at the middle shelf. If its label is too small, the wanted shelf can
only be to its right; if too large, only to its left. Each look halves
what is left, so about $\log_2(n)$ looks suffice: 17 for 100,000 shelves.

Keep the half-open range [lo, hi) and stop when it is empty. Compute the
middle as lo + (hi - lo) / 2, which cannot overflow.

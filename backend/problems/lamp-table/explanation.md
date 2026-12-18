Reuse the counts you already have. Shifting `i` one place right drops
its lowest bit and gives a smaller number whose count is known, so
`count[i] = count[i >> 1] + (i & 1)`. Another way: `i & (i - 1)` clears
the lowest set bit, so `count[i] = count[i & (i - 1)] + 1`.

One step per number: $O(n)$ time. Counting the bits of every number
separately costs $O(n \log n)$.

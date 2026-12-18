Build the answer bit by bit: 32 times, shift the result one place left,
copy the lowest bit of `n` into it with `| (n & 1)`, and shift `n` one
place right. The bit read first ends up shifted furthest, at position
31.

Always 32 steps: $O(1)$. If you reverse many numbers, swap halves instead:
16-bit halves, then bytes, then nibbles, pairs and single bits, five
steps with masks.

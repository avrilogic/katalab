Look at the lowest bit with n & 1 and shift right until n is 0: one step
per bit. Faster: n & (n - 1) clears the lowest set bit, so you need one
step per lamp that is lit.

Most languages also have this built in (`count_ones`, `bits.OnesCount`,
`__builtin_popcountll`, `int.bit_count`); writing it once yourself shows
why they are fast.

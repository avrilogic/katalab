A game studio builds its levels from random seeds. To test the generator
on two levels that are as unlike as possible, the testers take the two
seeds that differ in the most valuable bits: they compare seeds with
exclusive or (xor) and look for the pair with the largest result.

Write `widest_xor`, which returns the largest `a xor b` over two seeds at
different positions of the list. With fewer than two seeds it returns 0.

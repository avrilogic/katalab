Whether `s × s ≤ tiles` holds switches from true to false once as s
grows, so binary search for the last s where it holds, between 0 and
`tiles`. Ask `s ≤ tiles / s` instead of `s × s ≤ tiles`: for s near
$10^{18}$ the product does not fit in 64 bits, the quotient always does.

About 60 steps: $O(\log n)$ time, $O(1)$ memory. Counting s up one by one
takes $10^9$ steps for the largest inputs; a floating-point square root
can be off by one at this size.

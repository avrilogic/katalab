If a pace works, every faster one works too. So the answer is the first
pace that works, and binary search finds it between 1 and the largest
pile. Checking a pace costs one pass: the sum of $\lceil \text{pile} / k \rceil$.

$O(n \log \max)$ time, $O(1)$ memory. Use integer arithmetic for the ceiling:
(pile + k - 1) / k.

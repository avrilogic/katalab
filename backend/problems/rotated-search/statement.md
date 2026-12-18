The seats of a carousel carry numbers that increase all the way round,
but the operator wrote them down starting from an arbitrary seat, so the
list increases, drops once, and increases again: `[40, 52, 3, 17, 28]`.
The numbers are different from each other.

Write `find_seat`, which returns the position of `wanted` in the list,
or -1. It should need about $\log_2(n)$ looks, not n.

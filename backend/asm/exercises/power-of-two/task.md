Write

```c
long power_of_two(unsigned long x);  // 1 if x is 1, 2, 4, 8, ..., else 0
```

A power of two has exactly one bit set. Subtracting 1 clears that bit and
sets all below it, so `x & (x - 1)` is 0 exactly for powers of two, and
for 0, which is none.

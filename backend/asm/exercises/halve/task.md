Write

```c
long halve(long x);  // x / 2, rounded down: halve(-7) is -4
```

`shr` shifts zeros in from the left: it treats the number as unsigned and
breaks negative ones. `sar` copies the sign bit instead, so it divides a
signed number by two, rounding toward minus infinity, unlike C's `/`.

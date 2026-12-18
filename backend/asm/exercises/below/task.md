Write

```c
long below(unsigned long a, unsigned long b);  // 1 if a < b, else 0
```

The same bits mean different numbers signed and unsigned: all bits set is
-1 signed and 18446744073709551615 unsigned. `cmp` sets the flags for both;
the jump decides how they are read. `jl` reads them signed, `jb` unsigned.
`setb al` writes 1 into `al` when "below" holds, without a jump.

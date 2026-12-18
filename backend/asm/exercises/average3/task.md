Write

```c
long average3(long a, long b, long c);  // (a + b + c) / 3, rounded toward zero
```

`a`, `b` and `c` come in `rdi`, `rsi` and `rdx`.

Signed division is `idiv r`: it divides the 128-bit number in `rdx:rax` by
`r` and leaves the quotient in `rax`, the remainder in `rdx`. Before it,
`cqo` fills `rdx` with the sign of `rax`. Mind that `rdx` holds `c` at the
start.

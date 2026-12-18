Write

```c
long weighted(long a, long b, long c, long d, long e, long f);
// a + 2b + 3c + 4d + 5e + 6f
```

The six arguments come in `rdi`, `rsi`, `rdx`, `rcx`, `r8` and `r9`, in
this order. `imul rax, rsi, 2` multiplies `rsi` by 2 into `rax`; `lea` can
add and scale too: `lea rax, [rax + rsi*2]`.

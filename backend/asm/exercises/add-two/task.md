Write the function

```c
long add(long a, long b);
```

A small C program calls it with test values and prints what comes back.

By the calling convention, `a` arrives in `rdi`, `b` in `rsi`, and the
result is what is in `rax` at `ret`.

`.globl add` makes the label visible to the C program.

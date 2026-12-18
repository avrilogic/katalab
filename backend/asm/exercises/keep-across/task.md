Write

```c
long sum_squares(long a, long b);  // square(a) + square(b)
```

`square` is a C function of the harness. Like any C function it may
change `rax`, `rcx`, `rdx`, `rsi`, `rdi` and `r8` to `r11`, and this one
does. Keep `b` and the first square in registers it must give back, `rbx`
and `r12`, after saving their old values with `push`; restore them with
`pop`, in the opposite order. Two pushes leave `rsp` 8 off at the call; a
third word fixes it.

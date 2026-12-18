Write

```c
long apply_all(long *numbers, long count, long (*f)(long));
// replaces each number x by f(x) and returns the sum of the new numbers
```

`f` comes in `rdx` as an address; `call r13` calls the function whose
address is in `r13`. The function may change every register a callee may,
so keep the pointer, the count, `f` and the sum in `rbx`, `r12`, `r13` and
`r14`, saved on the stack first. Four pushes leave `rsp` 8 off: one more
word.

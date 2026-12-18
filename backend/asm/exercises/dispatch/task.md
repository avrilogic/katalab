Write

```c
long apply(long op, long a, long b);
// op 0: a + b, 1: a - b, 2: a * b, 3: a & b, anything else: 0
```

with a **jump table**: a list of the addresses of four labels in
`.rodata` (`.quad add_case, sub_case, ...`) and one jump, `jmp [rcx +
rdi*8]` with the address of the table in `rcx`.

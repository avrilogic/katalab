Write

```c
long sum(const long *numbers, long count);
```

The address comes in `rdi`, the count in `rsi`. An index register makes
the address: `[rdi + rcx*8]` is element `rcx`, as each takes 8 bytes.

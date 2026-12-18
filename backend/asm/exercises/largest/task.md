Write

```c
long largest(const long *numbers, long count);  // count is at least 1
```

Start with the first element and walk through the rest; `cmovg` copies a
value only if the comparison before said "greater", without a jump.

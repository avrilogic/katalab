A matrix of `long` is stored row by row: row 0, then row 1, and so on.
Write

```c
long at(const long *m, long cols, long row, long col);  // m[row * cols + col]
```

The arguments come in `rdi`, `rsi`, `rdx`, `rcx`.

Write

```c
long times8(long x);
```

without `imul`: shifting left by one bit doubles a number, so three bits
make eight times: `shl rax, 3`.

Write

```c
long low_byte(long x);  // x & 0xff, always from 0 to 255
```

Either mask with `and`, or use `movzx eax, dil`: it copies the lowest byte
of `rdi` and fills the rest with zeros.

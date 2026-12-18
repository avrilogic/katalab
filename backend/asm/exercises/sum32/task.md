Write

```c
long sum32(const int *numbers, long count);
```

An `int` is 4 bytes. `movsxd rdx, dword ptr [rdi + rcx*4]` loads one and
extends its sign to 64 bits, so -1 stays -1. A plain 32-bit load would
turn it into 4294967295 once added to a 64-bit sum.

Write

```c
long length(const char *text);  // like strlen
```

A string in C ends with a byte 0. Load one byte at a time:
`movzx edx, byte ptr [rdi + rax]` reads the byte at index `rax` and fills
the rest of `edx` with zeros.

x86-64 stores numbers **little endian**: the lowest byte at the lowest
address. Networks and many files use big endian. Write

```c
unsigned long flip(unsigned long x);  // 0x0102030405060708 -> 0x0807060504030201
```

`bswap rax` turns the eight bytes of a register around.

Without the C library a program owns everything: its start at `_start`,
its memory in `.data`, `.rodata` and `.bss`, and its end by `exit`.

```asm
.section .bss
buffer: .skip 64        # 64 bytes, all zero at the start
```

`.bss` holds memory that the program may write; it costs nothing in the
file.

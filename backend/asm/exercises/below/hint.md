`xor eax, eax`, `cmp rdi, rsi`, then `setb al`. The `xor` must come before
`cmp`, as it changes the flags.

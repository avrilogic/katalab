Registers are few; everything else lives in **memory**. Square brackets
mean "the memory at this address":

```asm
mov rax, [rdi]        # load 8 bytes from the address in rdi
mov rax, [rdi + 8]    # the 8 bytes after them
mov byte ptr [rdi], 0 # store one byte; the size must be said
```

A program talks to the outside only through the **kernel**: it puts a
number into `rax`, the arguments into `rdi`, `rsi` and `rdx`, and executes
`syscall`.

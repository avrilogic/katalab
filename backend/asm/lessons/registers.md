Assembly is the processor's own language, written as text. Every line is
one instruction, and most work on **registers**: sixteen places of 64 bits
inside the processor named `rax`, `rbx`, `rcx`, `rdx`, `rsi`, `rdi`, `rbp`,
`rsp` and `r8` to `r15`. Their lower halves have names of their own: `eax`
is the lower 32 bits of `rax`, `ax` the lower 16, `al` the lower 8.

This course writes x86-64 for Linux in **Intel syntax**, the order of the
manuals of Intel and AMD: the target comes first.

```asm
mov rax, 5      # rax = 5
add rax, rdi    # rax = rax + rdi
```

Comments start with `#`. A name followed by a colon is a **label**: a name
for the address of the next instruction.

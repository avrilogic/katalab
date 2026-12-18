`call f` pushes the address of the next instruction onto the **stack** and
jumps to `f`; `ret` pops it and jumps back. The stack grows downward: `push`
makes `rsp` smaller, `pop` larger.

On Linux, functions follow the **System V calling convention**: the first
six integer arguments come in `rdi`, `rsi`, `rdx`, `rcx`, `r8`, `r9`, the
result goes into `rax`. A function may change `rax`, `rcx`, `rdx`, `rsi`,
`rdi` and `r8` to `r11`; it must give back `rbx`, `rbp` and `r12` to `r15` as
it got them. At a `call`, `rsp` must be a multiple of 16.

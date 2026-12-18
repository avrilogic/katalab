With a pointer: while `n` is not zero, `mov rdx, [rdi]`, `imul rdx,
[rdi + 8]`, `add rax, rdx`, `add rdi, 16`, `dec rsi`.

`xor eax, eax` (a = 0), `mov edx, 1` (b = 1), then `n` times:
`lea rcx, [rax + rdx]`, `mov rax, rdx`, `mov rdx, rcx`. The answer is `a`.

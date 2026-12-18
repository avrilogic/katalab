`mov rax, [rdi]`, index `rcx` from 1. In the loop: `mov rdx, [rdi +
rcx*8]`, `cmp rdx, rax`, `cmovg rax, rdx`.

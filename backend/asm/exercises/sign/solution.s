.globl sign
sign:
    xor eax, eax
    test rdi, rdi
    je 1f           # zero
    mov rax, 1
    jg 1f           # positive; mov kept the flags
    mov rax, -1
1:
    ret

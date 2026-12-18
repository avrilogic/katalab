.globl ones
ones:
    xor eax, eax
1:
    test rdi, rdi
    je 2f
    mov rcx, rdi
    and ecx, 1          # the lowest bit
    add rax, rcx
    shr rdi, 1
    jmp 1b
2:
    ret

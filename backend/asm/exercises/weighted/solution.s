.globl weighted
weighted:
    mov rax, rdi
    lea rax, [rax + rsi*2]
    imul r10, rdx, 3
    add rax, r10
    lea rax, [rax + rcx*4]
    imul r10, r8, 5
    add rax, r10
    imul r10, r9, 6
    add rax, r10
    ret

.globl at
at:
    imul rdx, rsi           # row * cols
    add rdx, rcx            # + col
    mov rax, [rdi + rdx*8]
    ret

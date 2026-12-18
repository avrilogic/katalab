.globl flip
flip:
    mov rax, rdi
    bswap rax
    ret

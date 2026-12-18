.globl halve
halve:
    mov rax, rdi
    sar rax, 1          # keeps the sign
    ret

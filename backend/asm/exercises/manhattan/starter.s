.globl manhattan
manhattan:
    mov rax, [rdi]
    add rax, [rdi + 8]
    ret

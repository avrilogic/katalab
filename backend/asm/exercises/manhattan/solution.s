.globl manhattan
manhattan:
    mov rax, [rdi]          # x
    test rax, rax
    jns 1f
    neg rax
1:
    mov rcx, [rdi + 8]      # y
    test rcx, rcx
    jns 2f
    neg rcx
2:
    add rax, rcx
    ret

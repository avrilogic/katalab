.globl average3
average3:
    mov rax, rdi
    add rax, rsi
    add rax, rdx    # the sum, before rdx is needed
    mov rcx, 3
    cqo             # rdx:rax = the sum, sign extended
    idiv rcx        # rax = quotient
    ret

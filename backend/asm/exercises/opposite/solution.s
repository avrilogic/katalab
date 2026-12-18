.globl opposite
opposite:
    mov rax, rdi
    sub rax, rsi    # a - b
    neg rax         # b - a
    ret

.globl larger
larger:
    mov rax, rdi
    cmp rdi, rsi
    jge 1f          # a >= b: a stays
    mov rax, rsi
1:
    ret

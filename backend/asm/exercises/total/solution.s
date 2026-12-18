.globl total
total:
    xor eax, eax
1:
    test rsi, rsi
    jle 2f
    mov rdx, [rdi]          # price
    imul rdx, [rdi + 8]     # * count
    add rax, rdx
    add rdi, 16             # the next item
    dec rsi
    jmp 1b
2:
    ret

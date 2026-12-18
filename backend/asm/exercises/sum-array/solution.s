.globl sum
sum:
    xor eax, eax
    xor ecx, ecx
1:
    cmp rcx, rsi
    jge 2f
    add rax, [rdi + rcx*8]
    inc rcx
    jmp 1b
2:
    ret

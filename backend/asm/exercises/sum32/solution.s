.globl sum32
sum32:
    xor eax, eax
    xor ecx, ecx
1:
    cmp rcx, rsi
    jge 2f
    movsxd rdx, dword ptr [rdi + rcx*4]
    add rax, rdx
    inc rcx
    jmp 1b
2:
    ret

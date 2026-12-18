.globl same
same:
    xor ecx, ecx
1:
    movzx eax, byte ptr [rdi + rcx]
    movzx edx, byte ptr [rsi + rcx]
    cmp eax, edx
    jne 2f
    test eax, eax
    je 3f
    inc rcx
    jmp 1b
2:
    xor eax, eax
    ret
3:
    mov eax, 1
    ret

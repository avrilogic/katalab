.globl copy
copy:
    xor ecx, ecx
1:
    cmp rcx, rdx
    jge 2f
    mov al, byte ptr [rsi + rcx]
    mov byte ptr [rdi + rcx], al
    inc rcx
    jmp 1b
2:
    ret

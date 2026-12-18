.globl count
count:
    xor eax, eax
1:
    movzx edx, byte ptr [rdi]
    test dl, dl
    je 3f
    cmp dl, sil
    jne 2f
    inc rax
2:
    inc rdi
    jmp 1b
3:
    ret

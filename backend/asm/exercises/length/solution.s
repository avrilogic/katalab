.globl length
length:
    xor eax, eax
1:
    movzx edx, byte ptr [rdi + rax]
    test dl, dl
    je 2f
    inc rax
    jmp 1b
2:
    ret

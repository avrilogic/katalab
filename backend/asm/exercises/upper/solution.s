.globl upper
upper:
1:
    movzx eax, byte ptr [rdi]
    test al, al
    je 3f
    cmp al, 'a'
    jb 2f
    cmp al, 'z'
    ja 2f
    sub al, 32
    mov byte ptr [rdi], al
2:
    inc rdi
    jmp 1b
3:
    ret

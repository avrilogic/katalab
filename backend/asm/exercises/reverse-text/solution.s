.globl reverse
reverse:
    mov rsi, rdi
1:
    cmp byte ptr [rsi], 0
    je 2f
    inc rsi
    jmp 1b
2:
    dec rsi             # the last byte, or before the first
3:
    cmp rdi, rsi
    jae 4f
    mov al, byte ptr [rdi]
    mov dl, byte ptr [rsi]
    mov byte ptr [rdi], dl
    mov byte ptr [rsi], al
    inc rdi
    dec rsi
    jmp 3b
4:
    ret

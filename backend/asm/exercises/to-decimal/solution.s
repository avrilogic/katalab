.globl to_decimal
to_decimal:
    mov rax, rdi
    mov r8, rsi         # out
    mov ecx, 10
    xor r9d, r9d        # digits
1:
    xor edx, edx
    div rcx             # rax = x / 10, rdx = x % 10
    add rdx, '0'
    push rdx
    inc r9
    test rax, rax
    jne 1b
    mov rax, r9
2:
    pop rdx
    mov byte ptr [r8], dl
    inc r8
    dec r9
    jne 2b
    mov byte ptr [r8], 0
    ret

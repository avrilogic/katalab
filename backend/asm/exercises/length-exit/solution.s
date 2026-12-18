.globl _start
_start:
    lea rsi, [rip + text]
    xor edi, edi
1:
    cmp byte ptr [rsi + rdi], 0
    je 2f
    inc rdi
    jmp 1b
2:
    mov eax, 60         # exit(length)
    syscall

.section .rodata
text: .asciz "assembly is fun"

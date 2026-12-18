.globl _start
_start:
    lea rsi, [rip + text]
    xor edi, edi        # count the bytes here

    mov eax, 60
    syscall

.section .rodata
text: .asciz "assembly is fun"

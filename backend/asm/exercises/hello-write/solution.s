.globl _start
_start:
    mov eax, 1              # write
    mov edi, 1              # standard output
    lea rsi, [rip + message]
    mov edx, 16             # 15 characters and the new line
    syscall

    mov eax, 60             # exit(0)
    xor edi, edi
    syscall

.section .rodata
message:
    .ascii "Hello, KataLab!\n"

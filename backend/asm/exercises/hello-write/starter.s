.globl _start
_start:
    # write(1, message, length)

    mov eax, 60     # exit(0)
    xor edi, edi
    syscall

.section .rodata
message:
    .ascii "Hello, KataLab!\n"

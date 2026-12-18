.globl _start
_start:
    mov ebx, 1
    # a loop that writes the line for rbx, three times

    mov eax, 60
    xor edi, edi
    syscall

.section .bss
line: .skip 2

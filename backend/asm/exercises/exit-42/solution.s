.globl _start
_start:
    mov edi, 42     # the exit code
    mov eax, 60     # the system call exit
    syscall

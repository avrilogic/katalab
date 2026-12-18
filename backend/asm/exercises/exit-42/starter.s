.globl _start
_start:
    mov edi, 0      # the exit code
    mov eax, 60     # the system call exit
    syscall

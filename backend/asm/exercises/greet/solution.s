.globl greet
greet:
    sub rsp, 8              # rsp back to a multiple of 16
    lea rdi, [rip + text]
    call puts
    add rsp, 8
    ret

.section .rodata
text:
    .asciz "Hello from assembly"

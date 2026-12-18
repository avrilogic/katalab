.globl greet
greet:
    lea rdi, [rip + text]
    ret

.section .rodata
text:
    .asciz "Hello from assembly"

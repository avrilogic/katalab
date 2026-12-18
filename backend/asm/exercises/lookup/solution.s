.globl hours
hours:
    mov rax, -1
    cmp rdi, 6
    ja 1f                   # also negative days, as unsigned
    lea rcx, [rip + table]
    mov rax, [rcx + rdi*8]
1:
    ret

.section .rodata
table: .quad 0, 8, 8, 8, 8, 8, 4

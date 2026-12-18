.globl sum_to
sum_to:
    xor eax, eax
1:
    cmp rdi, 0
    jle 2f          # nothing more to add
    add rax, rdi
    dec rdi
    jmp 1b
2:
    ret

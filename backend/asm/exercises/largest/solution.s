.globl largest
largest:
    mov rax, [rdi]
    mov ecx, 1
1:
    cmp rcx, rsi
    jge 2f
    mov rdx, [rdi + rcx*8]
    cmp rdx, rax
    cmovg rax, rdx
    inc rcx
    jmp 1b
2:
    ret

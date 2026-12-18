.globl fib
fib:
    xor eax, eax        # a
    mov edx, 1          # b
1:
    test rdi, rdi
    jle 2f
    lea rcx, [rax + rdx]
    mov rax, rdx
    mov rdx, rcx
    dec rdi
    jmp 1b
2:
    ret

.globl apply_all
apply_all:
    push rbx
    push r12
    push r13
    push r14
    sub rsp, 8              # five words: rsp aligned at the call
    mov rbx, rdi            # the next number
    mov r12, rsi            # how many are left
    mov r13, rdx            # f
    xor r14d, r14d          # the sum
1:
    test r12, r12
    jle 2f
    mov rdi, [rbx]
    call r13
    mov [rbx], rax
    add r14, rax
    add rbx, 8
    dec r12
    jmp 1b
2:
    mov rax, r14
    add rsp, 8
    pop r14
    pop r13
    pop r12
    pop rbx
    ret

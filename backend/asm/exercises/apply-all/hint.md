```asm
    push rbx
    push r12
    push r13
    push r14
    sub rsp, 8
    mov rbx, rdi        # pointer
    mov r12, rsi        # count
    mov r13, rdx        # f
    xor r14d, r14d      # sum
1:  test r12, r12
    jle 2f
    mov rdi, [rbx]
    call r13
    mov [rbx], rax
    add r14, rax
    add rbx, 8
    dec r12
    jmp 1b
2:  mov rax, r14
    ...                 # and the stack back, in the opposite order
```

```asm
    push rbx
    push r12
    sub rsp, 8          # three words: aligned
    mov rbx, rsi        # b survives the call
    call square         # square(a), a is already in rdi
    mov r12, rax
    mov rdi, rbx
    call square
    add rax, r12
    add rsp, 8
    pop r12
    pop rbx
    ret
```

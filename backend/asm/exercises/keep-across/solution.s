.globl sum_squares
sum_squares:
    push rbx
    push r12
    sub rsp, 8          # three words: rsp aligned at the calls
    mov rbx, rsi        # b survives the call in rbx
    call square         # square(a)
    mov r12, rax
    mov rdi, rbx
    call square         # square(b)
    add rax, r12
    add rsp, 8
    pop r12
    pop rbx
    ret

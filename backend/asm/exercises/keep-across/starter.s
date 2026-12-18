.globl sum_squares
sum_squares:
    push rbx
    sub rsp, 16
    call square
    mov rbx, rax
    mov rdi, rsi        # b? not any more: square changed rsi
    call square
    add rax, rbx
    add rsp, 16
    pop rbx
    ret

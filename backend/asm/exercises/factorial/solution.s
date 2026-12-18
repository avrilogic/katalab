.globl factorial
factorial:
    mov eax, 1
    cmp rdi, 1
    jle 1f
    push rbx            # saved, and rsp aligned
    mov rbx, rdi
    lea rdi, [rdi - 1]
    call factorial
    imul rax, rbx
    pop rbx
1:
    ret

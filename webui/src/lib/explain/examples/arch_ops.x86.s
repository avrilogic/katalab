.intel_syntax noprefix
op_copy:
    mov rax, rdi
op_constant:
    mov eax, 5
op_load:
    mov rax, [rdi + 8]
op_store:
    mov [rdi + 8], rax
op_byte:
    movzx eax, byte ptr [rdi]
op_element:
    mov rax, [rdi + rsi*8]
op_global:
    lea rax, [rip + value]
op_add:
    add rax, rdi
op_subtract:
    sub rax, rdi
op_multiply:
    imul rax, rdi
op_shift:
    shl rax, 3
op_less:
    cmp rdi, rsi
    jl label
op_zero:
    test rdi, rdi
    je label
op_jump:
    jmp label
op_call:
    call f
op_return:
    ret
op_push:
    push rbx
op_pop:
    pop rbx
op_syscall:
    syscall
op_end:
label:

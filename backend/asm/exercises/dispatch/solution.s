.globl apply
apply:
    xor eax, eax
    cmp rdi, 3
    ja 9f                   # also negative ones
    lea rcx, [rip + cases]
    jmp [rcx + rdi*8]
add_case:
    lea rax, [rsi + rdx]
    ret
sub_case:
    mov rax, rsi
    sub rax, rdx
    ret
mul_case:
    mov rax, rsi
    imul rax, rdx
    ret
and_case:
    mov rax, rsi
    and rax, rdx
9:
    ret

.section .rodata
cases: .quad add_case, sub_case, mul_case, and_case

.globl times8
times8:
    mov rax, rdi
    shl rax, 3          # * 2 * 2 * 2
    ret

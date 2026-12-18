.globl power_of_two
power_of_two:
    xor eax, eax
    test rdi, rdi
    je 1f               # 0 is no power of two
    lea rcx, [rdi - 1]
    test rcx, rdi       # x & (x - 1)
    sete al
1:
    ret

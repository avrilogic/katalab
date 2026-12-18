.globl below
below:
    xor eax, eax
    cmp rdi, rsi
    setl al         # less, as signed numbers
    ret

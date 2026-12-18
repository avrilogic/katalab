.globl below
below:
    xor eax, eax
    cmp rdi, rsi
    setb al         # below, as unsigned numbers
    ret

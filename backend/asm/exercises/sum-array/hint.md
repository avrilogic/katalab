Keep the sum in `rax` and the index in `rcx`, both starting at 0. In the
loop: stop when `rcx` reaches `rsi`, add `[rdi + rcx*8]`, `inc rcx`, jump
back.

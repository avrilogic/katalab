`imul rdx, rsi` gives `row * cols`, `add rdx, rcx` the index, and
`mov rax, [rdi + rdx*8]` the element.

`movzx eax, dil` does it in one instruction; so does `mov rax, rdi`
followed by `and eax, 0xff` (a write to `eax` clears the upper half of `rax`).

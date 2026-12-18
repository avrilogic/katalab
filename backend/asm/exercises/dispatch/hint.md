```asm
    xor eax, eax
    cmp rdi, 3
    ja done
    lea rcx, [rip + cases]
    jmp [rcx + rdi*8]
add_case:
    lea rax, [rsi + rdx]
    ret
...
.section .rodata
cases: .quad add_case, sub_case, mul_case, and_case
```

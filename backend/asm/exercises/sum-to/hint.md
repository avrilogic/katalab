```asm
    xor eax, eax
loop:
    # stop when rdi <= 0
    add rax, rdi
    dec rdi
    jmp loop
```

Put the test at the top of the loop: `cmp rdi, 0` and `jle` to the end.

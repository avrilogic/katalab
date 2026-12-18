Three outcomes need two jumps. One way:

```asm
    xor eax, eax
    test rdi, rdi
    je done         # zero: rax stays 0
    mov rax, 1
    jg done
    mov rax, -1
done:
    ret
```

`mov` does not change the flags, so `jg` still sees the result of `test`.

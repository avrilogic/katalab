```asm
greet:
    sub rsp, 8
    lea rdi, [rip + text]
    call puts
    add rsp, 8
    ret
```

Without the alignment, `puts` may crash inside the C library.

A function that calls another one loses everything in `rax`, `rcx`,
`rdx`, `rsi`, `rdi` and `r8` to `r11`: the callee may change them. What must
survive a call goes into `rbx`, `rbp` or `r12` to `r15`, which the callee
must give back, after saving their old values with `push`. Or it goes onto
the stack, into the function's **frame**:

```asm
push rbp
mov rbp, rsp
sub rsp, 16         # room for locals at [rbp - 8] and [rbp - 16]
...
leave               # mov rsp, rbp; pop rbp
ret
```

A recursive function is nothing special: each call gets its own frame.

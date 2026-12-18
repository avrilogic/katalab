Add all three into `rax` first, while `rdx` still holds `c`. Then put 3
into another register, for example `rcx`, and:

```asm
cqo
idiv rcx
```

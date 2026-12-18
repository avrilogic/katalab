```asm
push qword ptr [rdi]
push qword ptr [rdi + 8]
push qword ptr [rdi + 16]
pop qword ptr [rdi]
...
```

Two more `pop`, into `[rdi + 8]` and `[rdi + 16]`.

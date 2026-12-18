Write

```c
void reverse3(long *numbers);  // {a, b, c} becomes {c, b, a}
```

Use the stack: `push` the three numbers in order, then `pop` them back into
the same places. What was pushed last comes out first. Every `push` needs
its `pop` before `ret`, or `ret` jumps to a wrong address.

`push qword ptr [rdi]` pushes the 8 bytes at that address directly.

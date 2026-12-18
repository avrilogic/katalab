Write

```c
void copy(char *to, const char *from, long n);
```

Copy exactly `n` bytes from `from` (`rsi`) to `to` (`rdi`). A byte at a time
is fine. (The string instruction `rep movsb` copies `rcx` bytes from `[rsi]`
to `[rdi]` in one go; it is worth a try once the loop works.)

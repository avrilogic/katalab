Print

```
1
2
3
```

with one `write` per line, from a loop. The text is not in the program:
make each line in a buffer of two bytes in `.bss`, the digit (`'0'` plus the
number) and a new line (10), then write the buffer. End with exit code 0.

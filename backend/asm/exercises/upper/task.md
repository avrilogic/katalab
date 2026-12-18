Write

```c
void upper(char *text);  // "Hello!" becomes "HELLO!"
```

Only `a` to `z` change: each is 32 more than its capital (`'a'` is 97,
`'A'` is 65). Leave every other byte as it is, and stop at the byte 0.

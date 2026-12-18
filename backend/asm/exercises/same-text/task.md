Write

```c
long same(const char *a, const char *b);  // 1 if both strings are equal, else 0
```

Walk through both at once. Two strings are equal if every byte is equal up
to and including the 0 at the end.

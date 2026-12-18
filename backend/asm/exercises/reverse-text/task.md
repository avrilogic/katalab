Write

```c
void reverse(char *text);  // "abc" becomes "cba"
```

Find the end first (the byte 0), then swap the first and the last byte, the
second and the second to last, and so on, until the two pointers meet.

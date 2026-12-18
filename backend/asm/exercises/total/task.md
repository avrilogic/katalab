Write

```c
struct item { long price; long count; };   // 16 bytes
long total(const struct item *items, long n);  // the sum of price * count
```

The scale of an address can only be 1, 2, 4 or 8, and an item is 16
bytes. Either shift the index (`shl rcx, 4`) into a byte offset, or move a
pointer forward by 16 each time.

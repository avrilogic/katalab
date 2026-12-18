Write

```c
long sign(long x);  // -1 if x < 0, 0 if x == 0, 1 if x > 0
```

`test rdi, rdi` sets the flags like `cmp rdi, 0` does, in fewer bytes.

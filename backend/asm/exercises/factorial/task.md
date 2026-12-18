Write

```c
long factorial(long n);  // n * (n - 1) * ... * 1, and 1 for n <= 1
```

recursively: for `n > 1`, call `factorial(n - 1)` and multiply the result
by `n`. `n` is lost in the call (`rdi` belongs to the callee), so keep it in
`rbx` and save `rbx` with `push` first; one `push` also keeps `rsp` a
multiple of 16.

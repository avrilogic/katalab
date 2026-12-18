Write

```c
long fib(long n);  // 0, 1, 1, 2, 3, 5, 8, ...: fib(0) = 0, fib(1) = 1
```

A loop with two registers holding two numbers in a row is much faster than
the recursion: in each step the pair `(a, b)` becomes `(b, a + b)`.

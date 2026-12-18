Write

```c
long second(const long *numbers);  // returns numbers[1]
```

`rdi` holds the address of the first number. Each `long` is 8 bytes, so
the second one starts 8 bytes later.

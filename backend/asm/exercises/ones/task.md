Write

```c
long ones(unsigned long x);  // how many bits of x are 1
```

In a loop: look at the lowest bit, add it to the count, shift `rdi` right
by one with `shr`, and go on while `rdi` is not zero. (`popcnt` does it in
one go; try the loop.)

Write

```c
struct point { long x; long y; };
long manhattan(const struct point *p);  // |x| + |y|
```

`x` is at offset 0, `y` at offset 8. For the size of a number: `neg` it if
it is negative.

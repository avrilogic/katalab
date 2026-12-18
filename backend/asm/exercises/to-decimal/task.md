Write

```c
long to_decimal(unsigned long x, char *out);
// writes the digits of x and a 0 into out, returns how many digits
```

Dividing by 10 gives the digits from the last to the first: `div` divides
`rdx:rax` by its operand, unsigned, and leaves the remainder in `rdx`; the
digit is `'0'` plus it. Push them onto the stack as they come, then pop
them into `out`: they come out in the right order. 0 has one digit.

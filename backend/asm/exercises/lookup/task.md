A shop is open 0 hours on Sunday (day 0), 8 hours from Monday to Friday
(days 1 to 5) and 4 hours on Saturday (day 6). Write

```c
long hours(long day);  // the hours of day 0 to 6, and -1 for any other day
```

with a table of seven numbers in `.rodata` and one load: `mov rax, [rcx +
rdi*8]` with the address of the table in `rcx`. Check the day first;
`cmp rdi, 6` with `ja` catches both too large and negative ones, as
unsigned they are huge.

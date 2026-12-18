Print exactly

```
Hello, KataLab!
```

followed by a new line, and end with the exit code 0. There is no
`printf`: ask the kernel with `write`:

| register | value |
|---|---|
| `rax` | 1, the number of `write` |
| `rdi` | 1, standard output |
| `rsi` | the address of the bytes |
| `rdx` | how many bytes |

The text is already in the program, under the label `message`.
`lea rsi, [rip + message]` puts its address into `rsi`.

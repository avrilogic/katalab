Every program ends with an **exit code**, a number from 0 to 255 that its
caller can read; `echo $?` shows it in a shell. 0 means success.

This program has no C library and no `main`: it starts at the label
`_start`. To end, it asks the kernel with the system call `exit`:

| register | value |
|---|---|
| `rax` | 60, the number of `exit` |
| `rdi` | the exit code |

then the instruction `syscall`. Make the program end with **42**.

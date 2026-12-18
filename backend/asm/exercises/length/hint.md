Count in `rax`, starting at 0. Read the byte at `[rdi + rax]`; if it is 0
(`test dl, dl`, `je`), you are done; otherwise `inc rax` and go on.

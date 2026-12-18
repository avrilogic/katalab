Let `rsi` walk to the 0, then `dec rsi` to point at the last byte. While
`rdi` is below `rsi`: load both bytes into `al` and `dl`, store them crossed,
`inc rdi`, `dec rsi`. Mind the empty string: there is no last byte.

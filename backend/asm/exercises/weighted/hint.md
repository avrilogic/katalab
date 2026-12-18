Build the sum in `rax`: start with `rdi`, then add each register times its
weight. For a factor without `lea` (3, 5, 6) use `imul r10, rdx, 3` and
`add rax, r10`. `r10` and `r11` are free to use.
